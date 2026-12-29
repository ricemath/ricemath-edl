package edl

import "math"

// The six numbers of the settings that the plasma functions use, in the order of plasmaConsts.
const (
	nSet  = 6
	iEps0 = iota - 1
	iMe
	iQe
	iK
	iH
	iC0
)

// setPartials are the partial derivatives of a result with respect to the six numbers of the settings.
type setPartials [nSet]float64

// setVar is the variance that the standard deviations of the settings add to a result.
func setVar(c plasmaConsts, part setPartials) float64 {
	var v float64
	for i := range part {
		v += sq(part[i] * c.sd[i])
	}
	return v
}

// plasmaCore gives the value, the partials of the inputs and the partials of the settings.
type plasmaCore func(c plasmaConsts, v []float64) (float64, []float64, setPartials, error)

// plasmaPropagate is the shared body of the Propagate forms of the plasma module.
func plasmaPropagate(s *Settings, n int, core plasmaCore, values, stdDevs []float64, correlation [][]float64,
	ranges []interval, names []string) (Propagated, error) {
	if err := shape(n, values, stdDevs, correlation); err != nil {
		return Propagated{}, err
	}
	c, err := plasmaSettings(s)
	if err != nil {
		return Propagated{}, err
	}
	value, gradient, part, err := core(c, values)
	if err != nil {
		return Propagated{}, err
	}
	return propagate(value, gradient, values, stdDevs, correlation, ranges, names, setVar(c, part))
}

type sahaResult struct {
	x, dxdt float64
	dtIn    [4]float64
	dtSet   setPartials
}

func sahaD(c plasmaConsts, v []float64) (sahaResult, error) {
	x, err := saha(c, v[0], v[1], v[2], v[3])
	if err != nil {
		return sahaResult{}, err
	}
	temp, p, chiEv, g := v[0], v[1], v[2], v[3]
	kt := c.k * temp
	chi := chiEv * c.qe
	t := math.Log(2*g) + 1.5*math.Log(twoPi*c.me*kt/(c.h*c.h)) - chi/kt + math.Log(kt/p)
	omx2 := math.Exp(-t) / (1 + math.Exp(-t))
	if t < 0 {
		omx2 = 1 / (1 + math.Exp(t))
	}
	r := sahaResult{x: x, dxdt: 0.5 * x * omx2}
	r.dtIn = [4]float64{2.5/temp + chi/(kt*temp), -1 / p, -c.qe / kt, 1 / g}
	r.dtSet[iMe] = 1.5 / c.me
	r.dtSet[iQe] = -chiEv / kt
	r.dtSet[iK] = 2.5/c.k + chi/(c.k*kt)
	r.dtSet[iH] = -3 / c.h
	return r, nil
}

func ionCore(c plasmaConsts, v []float64) (float64, []float64, setPartials, error) {
	s, err := sahaD(c, v)
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	gi := make([]float64, 4)
	var gs setPartials
	for i := range gi {
		gi[i] = s.dxdt * s.dtIn[i]
	}
	for i := range gs {
		gs[i] = s.dxdt * s.dtSet[i]
	}
	return s.x, gi, gs, nil
}

func densCore(c plasmaConsts, v []float64) (float64, []float64, setPartials, error) {
	s, err := sahaD(c, v)
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	temp, p := v[0], v[1]
	u := s.x / (1 + s.x)
	du := 1 / sq(1+s.x) * s.dxdt
	total := p / (c.k * temp)
	n, err := finite(u*total, "pressure")
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	gi := make([]float64, 4)
	for i := range gi {
		gi[i] = total * du * s.dtIn[i]
	}
	gi[0] -= n / temp
	gi[1] += u / (c.k * temp)
	var gs setPartials
	for i := range gs {
		gs[i] = total * du * s.dtSet[i]
	}
	gs[iK] -= n / c.k
	return n, gi, gs, nil
}

func pfCore(c plasmaConsts, v []float64) (float64, []float64, setPartials, error) {
	n := v[0]
	if err := check(n, nonNegative, "electron_density"); err != nil {
		return 0, nil, setPartials{}, err
	}
	f, err := finite(math.Sqrt(n*c.qe*c.qe/(c.eps0*c.me))/twoPi, "electron_density")
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	dn := inf
	if n != 0 {
		dn = f / (2 * n)
	}
	var gs setPartials
	gs[iEps0] = -f / (2 * c.eps0)
	gs[iMe] = -f / (2 * c.me)
	gs[iQe] = f / c.qe
	return f, []float64{dn}, gs, nil
}

func critCore(c plasmaConsts, v []float64) (float64, []float64, setPartials, error) {
	f := v[0]
	if err := check(f, positive, "frequency"); err != nil {
		return 0, nil, setPartials{}, err
	}
	w := twoPi * f
	n, err := finite(c.eps0*c.me*w*w/(c.qe*c.qe), "frequency")
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	var gs setPartials
	gs[iEps0] = n / c.eps0
	gs[iMe] = n / c.me
	gs[iQe] = -2 * n / c.qe
	return n, []float64{2 * n / f}, gs, nil
}

func debyeCore(c plasmaConsts, v []float64) (float64, []float64, setPartials, error) {
	temp, n := v[0], v[1]
	if err := check(temp, positive, "temperature"); err != nil {
		return 0, nil, setPartials{}, err
	}
	if err := check(n, positive, "electron_density"); err != nil {
		return 0, nil, setPartials{}, err
	}
	l, err := finite(math.Sqrt(c.eps0*c.k*temp/(n*c.qe*c.qe)), "electron_density")
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	var gs setPartials
	gs[iEps0] = l / (2 * c.eps0)
	gs[iK] = l / (2 * c.k)
	gs[iQe] = -l / c.qe
	return l, []float64{l / (2 * temp), -l / (2 * n)}, gs, nil
}

type indexResult struct {
	re, im   float64
	dRe, dIm [3]float64
	sRe, sIm setPartials
}

func indexCore(c plasmaConsts, v []float64) (indexResult, error) {
	re, im, err := refractiveIndex(c, v[0], v[1], v[2])
	if err != nil {
		return indexResult{}, err
	}
	n, f, nu := v[0], v[1], v[2]
	q := c.qe * c.qe / (c.eps0 * c.me)
	w := twoPi * f
	d := w*w + nu*nu
	qn := q * n / d
	a := 1 - qn
	b := -(nu / w) * qn
	m := math.Hypot(a, b)
	// ds = d eps conj(s) / (2 |eps|), since |s|^2 = |eps|.
	ds := func(da, db float64) (float64, float64) {
		return (da*re + db*im) / (2 * m), (db*re - da*im) / (2 * m)
	}
	d2 := d * d
	var r indexResult
	r.re, r.im = re, im
	r.dRe[0], r.dIm[0] = ds(-q/d, -(nu/w)*q/d)
	r.dRe[1], r.dIm[1] = ds(q*n/d2*(2*w*twoPi), twoPi*nu*q*n*(d+2*w*w)/sq(w*d))
	r.dRe[2], r.dIm[2] = ds(q*n*2*nu/d2, -q*n*(w*w-nu*nu)/(w*d2))
	// The settings enter only through q = e^2 / (eps_0 m_e); d eps / d q = (a - 1, b) / q.
	rq, iq := ds((a-1)/q, b/q)
	r.sRe[iEps0], r.sIm[iEps0] = -rq*q/c.eps0, -iq*q/c.eps0
	r.sRe[iMe], r.sIm[iMe] = -rq*q/c.me, -iq*q/c.me
	r.sRe[iQe], r.sIm[iQe] = 2*rq*q/c.qe, 2*iq*q/c.qe
	return r, nil
}

func attCore(c plasmaConsts, v []float64) (float64, []float64, setPartials, error) {
	i, err := indexCore(c, v)
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	w := twoPi * v[1]
	k := dbPerNeper * w / c.c0
	att, err := finite(-k*i.im, "electron_density")
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	g := make([]float64, 3)
	for j := range g {
		g[j] = -k * i.dIm[j]
	}
	g[1] += att / v[1]
	var gs setPartials
	for j := range gs {
		gs[j] = -k * i.sIm[j]
	}
	gs[iC0] = -att / c.c0
	return att, g, gs, nil
}

func layerCore(c plasmaConsts, v []float64) (float64, []float64, setPartials, error) {
	if err := check(v[3], nonNegative, "thickness"); err != nil {
		return 0, nil, setPartials{}, err
	}
	att, g, gs, err := attCore(c, v[:3])
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	total, err := finite(att*v[3], "thickness")
	if err != nil {
		return 0, nil, setPartials{}, err
	}
	for j := range gs {
		gs[j] *= v[3]
	}
	return total, []float64{g[0] * v[3], g[1] * v[3], g[2] * v[3], att}, gs, nil
}

var (
	ionRanges   = []interval{positive, positive, positive, positive}
	ionNames    = []string{"temperature", "pressure", "ionization_energy_ev", "partition_ratio"}
	idxRanges   = []interval{nonNegative, positive, nonNegative}
	idxNames    = []string{"electron_density", "frequency", "collision_frequency"}
	layerRanges = []interval{nonNegative, positive, nonNegative, nonNegative}
	layerNames  = []string{"electron_density", "frequency", "collision_frequency", "thickness"}
)

// IonizationFractionU is IonizationFractionWith with one Measured for each input. The standard
// deviations of the settings are in the variance. s nil gives the default settings.
func IonizationFractionU(s *Settings, temperature, pressure, ionizationEnergyEv, partitionRatio Measured) (Uncertain, error) {
	v, sd := measuredParts(temperature, pressure, ionizationEnergyEv, partitionRatio)
	return uncertain(IonizationFractionPropagate(s, v, sd, nil))
}

// IonizationFractionPropagate is the low-level form: values and standard deviations in the order of
// the plain call, an optional correlation matrix (nil for none) and the full gradient.
func IonizationFractionPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return plasmaPropagate(s, 4, ionCore, values, stdDevs, correlation, ionRanges, ionNames)
}

// ElectronDensityU is ElectronDensityWith with one Measured for each input (s nil gives the defaults).
func ElectronDensityU(s *Settings, temperature, pressure, ionizationEnergyEv, partitionRatio Measured) (Uncertain, error) {
	v, sd := measuredParts(temperature, pressure, ionizationEnergyEv, partitionRatio)
	return uncertain(ElectronDensityPropagate(s, v, sd, nil))
}

// ElectronDensityPropagate is the low-level form with correlated inputs and the full gradient.
func ElectronDensityPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return plasmaPropagate(s, 4, densCore, values, stdDevs, correlation, ionRanges, ionNames)
}

// PlasmaFrequencyU is PlasmaFrequencyWith with a Measured electron density (s nil gives the defaults).
// It returns ErrUnavailable for a density 0 with a standard deviation above 0.
func PlasmaFrequencyU(s *Settings, electronDensity Measured) (Uncertain, error) {
	v, sd := measuredParts(electronDensity)
	return uncertain(PlasmaFrequencyPropagate(s, v, sd, nil))
}

// PlasmaFrequencyPropagate is the low-level form with the full gradient.
func PlasmaFrequencyPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return plasmaPropagate(s, 1, pfCore, values, stdDevs, correlation, []interval{nonNegative}, []string{"electron_density"})
}

// CriticalElectronDensityU is CriticalElectronDensityWith with a Measured frequency (s nil gives the defaults).
func CriticalElectronDensityU(s *Settings, frequency Measured) (Uncertain, error) {
	v, sd := measuredParts(frequency)
	return uncertain(CriticalElectronDensityPropagate(s, v, sd, nil))
}

// CriticalElectronDensityPropagate is the low-level form with the full gradient.
func CriticalElectronDensityPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return plasmaPropagate(s, 1, critCore, values, stdDevs, correlation, []interval{positive}, []string{"frequency"})
}

// DebyeLengthU is DebyeLengthWith with one Measured for each input (s nil gives the defaults).
func DebyeLengthU(s *Settings, temperature, electronDensity Measured) (Uncertain, error) {
	v, sd := measuredParts(temperature, electronDensity)
	return uncertain(DebyeLengthPropagate(s, v, sd, nil))
}

// DebyeLengthPropagate is the low-level form with the full gradient.
func DebyeLengthPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return plasmaPropagate(s, 2, debyeCore, values, stdDevs, correlation, []interval{positive, positive},
		[]string{"temperature", "electron_density"})
}

// PlasmaAttenuationDbPerMU is PlasmaAttenuationDbPerMWith with one Measured for each input (s nil gives the defaults).
func PlasmaAttenuationDbPerMU(s *Settings, electronDensity, frequency, collisionFrequency Measured) (Uncertain, error) {
	v, sd := measuredParts(electronDensity, frequency, collisionFrequency)
	return uncertain(PlasmaAttenuationDbPerMPropagate(s, v, sd, nil))
}

// PlasmaAttenuationDbPerMPropagate is the low-level form with the full gradient.
func PlasmaAttenuationDbPerMPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return plasmaPropagate(s, 3, attCore, values, stdDevs, correlation, idxRanges, idxNames)
}

// LayerAttenuationDbU is LayerAttenuationDbWith with one Measured for each input (s nil gives the defaults).
func LayerAttenuationDbU(s *Settings, electronDensity, frequency, collisionFrequency, thickness Measured) (Uncertain, error) {
	v, sd := measuredParts(electronDensity, frequency, collisionFrequency, thickness)
	return uncertain(LayerAttenuationDbPropagate(s, v, sd, nil))
}

// LayerAttenuationDbPropagate is the low-level form with the full gradient.
func LayerAttenuationDbPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return plasmaPropagate(s, 4, layerCore, values, stdDevs, correlation, layerRanges, layerNames)
}

// PlasmaRefractiveIndexU is PlasmaRefractiveIndexWith with one Measured for each input; it returns the
// real and the imaginary part (s nil gives the defaults).
func PlasmaRefractiveIndexU(s *Settings, electronDensity, frequency, collisionFrequency Measured) (re, im Uncertain, err error) {
	v, sd := measuredParts(electronDensity, frequency, collisionFrequency)
	p, err := PlasmaRefractiveIndexPropagate(s, v, sd, nil)
	return p[0].Output, p[1].Output, err
}

// PlasmaRefractiveIndexPropagate is the low-level form: it returns two Propagated values, the real part
// first and then the imaginary part.
func PlasmaRefractiveIndexPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) ([2]Propagated, error) {
	var out [2]Propagated
	if err := shape(3, values, stdDevs, correlation); err != nil {
		return out, err
	}
	c, err := plasmaSettings(s)
	if err != nil {
		return out, err
	}
	i, err := indexCore(c, values)
	if err != nil {
		return out, err
	}
	if out[0], err = propagate(i.re, i.dRe[:], values, stdDevs, correlation, idxRanges, idxNames, setVar(c, i.sRe)); err != nil {
		return [2]Propagated{}, err
	}
	if out[1], err = propagate(i.im, i.dIm[:], values, stdDevs, correlation, idxRanges, idxNames, setVar(c, i.sIm)); err != nil {
		return [2]Propagated{}, err
	}
	return out, nil
}
