package edl

import "math"

var (
	entryAngle = interval{lo: -math.Pi / 2, hi: 0, loClosed: true}
	bankRange  = interval{lo: -math.Pi, hi: math.Pi, loClosed: true, hiClosed: true}
)

// ---- a. Ballistic coefficient ----

func bcCore(v []float64) (float64, []float64, float64, error) {
	if err := checkAll(argCheck{v[0], positive, "mass"}, argCheck{v[1], positive, "drag_coefficient"},
		argCheck{v[2], positive, "area"}); err != nil {
		return 0, nil, 0, err
	}
	beta, err := finite(v[0]/(v[1]*v[2]), "mass")
	if err != nil {
		return 0, nil, 0, err
	}
	return beta, []float64{1 / (v[1] * v[2]), -beta / v[1], -beta / v[2]}, 0, nil
}

// BallisticCoefficient gives the ballistic coefficient m / (Cd A) in kg/m^2: mass in kg, drag
// coefficient (no unit) and area in m^2, each above 0.
func BallisticCoefficient(mass, dragCoefficient, area float64) (float64, error) {
	return plain(bcCore, mass, dragCoefficient, area)
}

// BallisticCoefficientU is BallisticCoefficient with one Measured for each input.
func BallisticCoefficientU(mass, dragCoefficient, area Measured) (Uncertain, error) {
	v, s := measuredParts(mass, dragCoefficient, area)
	return uncertain(BallisticCoefficientPropagate(v, s, nil))
}

// BallisticCoefficientPropagate is the low-level form: values and standard deviations in the order of
// the plain call, an optional correlation matrix (nil for none) and the full gradient.
func BallisticCoefficientPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(3, bcCore, values, stdDevs, correlation,
		[]interval{positive, positive, positive}, []string{"mass", "drag_coefficient", "area"})
}

// ---- b. Ballistic entry speed ----

func besCore(v []float64) (float64, []float64, float64, error) {
	ve, ga, rho, h, beta := v[0], v[1], v[2], v[3], v[4]
	if err := checkAll(argCheck{ve, positive, "entry_speed"}, argCheck{ga, entryAngle, "entry_angle"},
		argCheck{rho, nonNegative, "density"}, argCheck{h, positive, "scale_height"},
		argCheck{beta, positive, "ballistic_coefficient"}); err != nil {
		return 0, nil, 0, err
	}
	s, c := math.Sin(ga), math.Cos(ga)
	e := rho * h / (2 * beta * s)
	ex := math.Exp(e)
	speed, err := finite(ve*ex, "entry_speed")
	if err != nil {
		return 0, nil, 0, err
	}
	return speed, []float64{ex, -speed * e * c / s, speed * h / (2 * beta * s), speed * e / h, -speed * e / beta}, 0, nil
}

// BallisticEntrySpeed gives the speed on a straight ballistic entry,
// V_E exp(rho H / (2 beta sin g_E)) in m/s: entry speed in m/s, entry angle in rad (from -pi/2 up to,
// not including, 0), density in kg/m^3 (0 or more), scale height in m and ballistic coefficient in kg/m^2.
func BallisticEntrySpeed(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient float64) (float64, error) {
	return plain(besCore, entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient)
}

// BallisticEntrySpeedU is BallisticEntrySpeed with one Measured for each input.
func BallisticEntrySpeedU(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient Measured) (Uncertain, error) {
	v, s := measuredParts(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient)
	return uncertain(BallisticEntrySpeedPropagate(v, s, nil))
}

// BallisticEntrySpeedPropagate is the low-level form with correlated inputs and the full gradient.
func BallisticEntrySpeedPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(5, besCore, values, stdDevs, correlation,
		[]interval{positive, entryAngle, nonNegative, positive, positive},
		[]string{"entry_speed", "entry_angle", "density", "scale_height", "ballistic_coefficient"})
}

// ---- c. Peak deceleration ----

func pdCore(v []float64) (float64, []float64, float64, error) {
	ve, ga, h := v[0], v[1], v[2]
	if err := checkAll(argCheck{ve, positive, "entry_speed"}, argCheck{ga, entryAngle, "entry_angle"},
		argCheck{h, positive, "scale_height"}); err != nil {
		return 0, nil, 0, err
	}
	e := math.Exp(1)
	s, c := math.Sin(ga), math.Cos(ga)
	a, err := finite(-ve*ve*s/(2*e*h), "entry_speed")
	if err != nil {
		return 0, nil, 0, err
	}
	return a, []float64{-ve * s / (e * h), -ve * ve * c / (2 * e * h), -a / h}, 0, nil
}

var pdRanges = []interval{positive, entryAngle, positive}
var pdNames = []string{"entry_speed", "entry_angle", "scale_height"}

// BallisticPeakDeceleration gives the peak deceleration of a ballistic entry, -V_E^2 sin g_E / (2 e H)
// in m/s^2: entry speed in m/s, entry angle in rad (-pi/2 up to, not including, 0), scale height in m.
func BallisticPeakDeceleration(entrySpeed, entryAngle, scaleHeight float64) (float64, error) {
	return plain(pdCore, entrySpeed, entryAngle, scaleHeight)
}

// BallisticPeakDecelerationU is BallisticPeakDeceleration with one Measured for each input.
func BallisticPeakDecelerationU(entrySpeed, entryAngle, scaleHeight Measured) (Uncertain, error) {
	v, s := measuredParts(entrySpeed, entryAngle, scaleHeight)
	return uncertain(BallisticPeakDecelerationPropagate(v, s, nil))
}

// BallisticPeakDecelerationPropagate is the low-level form with correlated inputs and the full gradient.
func BallisticPeakDecelerationPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(3, pdCore, values, stdDevs, correlation, pdRanges, pdNames)
}

func entryGravity(s *Settings) (Measured, error) {
	if s == nil {
		d := DefaultSettings()
		s = &d
	}
	g := s.StandardGravity
	if positive.contains(g.Value) && isFinite(g.StdDev) && g.StdDev >= 0 {
		return g, nil
	}
	return Measured{}, &Error{Kind: KindBadSetting, Argument: "standard_gravity"}
}

func pdgCore(s *Settings) core {
	return func(v []float64) (float64, []float64, float64, error) {
		g0, err := entryGravity(s)
		if err != nil {
			return 0, nil, 0, err
		}
		a, grad, _, err := pdCore(v)
		if err != nil {
			return 0, nil, 0, err
		}
		value := a / g0.Value
		part := value / g0.Value * g0.StdDev
		return value, []float64{grad[0] / g0.Value, grad[1] / g0.Value, grad[2] / g0.Value}, part * part, nil
	}
}

// BallisticPeakDecelerationG gives the peak deceleration in g, with the default settings.
func BallisticPeakDecelerationG(entrySpeed, entryAngle, scaleHeight float64) (float64, error) {
	return BallisticPeakDecelerationGWith(nil, entrySpeed, entryAngle, scaleHeight)
}

// BallisticPeakDecelerationGWith is BallisticPeakDecelerationG with the settings of the caller (nil
// gives the defaults). It uses the setting standard_gravity.
func BallisticPeakDecelerationGWith(s *Settings, entrySpeed, entryAngle, scaleHeight float64) (float64, error) {
	return plain(pdgCore(s), entrySpeed, entryAngle, scaleHeight)
}

// BallisticPeakDecelerationGU is BallisticPeakDecelerationG with one Measured for each input.
func BallisticPeakDecelerationGU(s *Settings, entrySpeed, entryAngle, scaleHeight Measured) (Uncertain, error) {
	v, sd := measuredParts(entrySpeed, entryAngle, scaleHeight)
	return uncertain(BallisticPeakDecelerationGPropagate(s, v, sd, nil))
}

// BallisticPeakDecelerationGPropagate is the low-level form; the standard deviation of standard_gravity
// adds its part to the variance.
func BallisticPeakDecelerationGPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(3, pdgCore(s), values, stdDevs, correlation, pdRanges, pdNames)
}

// ---- d. Peak density and speed ----

func ppdCore(v []float64) (float64, []float64, float64, error) {
	beta, ga, h := v[0], v[1], v[2]
	if err := checkAll(argCheck{beta, positive, "ballistic_coefficient"}, argCheck{ga, entryAngle, "entry_angle"},
		argCheck{h, positive, "scale_height"}); err != nil {
		return 0, nil, 0, err
	}
	s, c := math.Sin(ga), math.Cos(ga)
	rho, err := finite(-beta*s/h, "ballistic_coefficient")
	if err != nil {
		return 0, nil, 0, err
	}
	return rho, []float64{-s / h, -beta * c / h, -rho / h}, 0, nil
}

// BallisticPeakDensity gives the density at the peak deceleration, -beta sin g_E / H in kg/m^3:
// ballistic coefficient in kg/m^2, entry angle in rad (-pi/2 up to, not including, 0), scale height in m.
func BallisticPeakDensity(ballisticCoefficient, entryAngle, scaleHeight float64) (float64, error) {
	return plain(ppdCore, ballisticCoefficient, entryAngle, scaleHeight)
}

// BallisticPeakDensityU is BallisticPeakDensity with one Measured for each input.
func BallisticPeakDensityU(ballisticCoefficient, entryAngle, scaleHeight Measured) (Uncertain, error) {
	v, s := measuredParts(ballisticCoefficient, entryAngle, scaleHeight)
	return uncertain(BallisticPeakDensityPropagate(v, s, nil))
}

// BallisticPeakDensityPropagate is the low-level form with correlated inputs and the full gradient.
func BallisticPeakDensityPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(3, ppdCore, values, stdDevs, correlation,
		[]interval{positive, entryAngle, positive}, []string{"ballistic_coefficient", "entry_angle", "scale_height"})
}

func ppsCore(v []float64) (float64, []float64, float64, error) {
	if err := check(v[0], positive, "entry_speed"); err != nil {
		return 0, nil, 0, err
	}
	k := math.Exp(-0.5)
	return v[0] * k, []float64{k}, 0, nil
}

// BallisticPeakSpeed gives the speed at the peak deceleration, V_E exp(-1/2) in m/s (entry speed in
// m/s, above 0).
func BallisticPeakSpeed(entrySpeed float64) (float64, error) {
	return plain(ppsCore, entrySpeed)
}

// BallisticPeakSpeedU is BallisticPeakSpeed with one Measured for the input.
func BallisticPeakSpeedU(entrySpeed Measured) (Uncertain, error) {
	v, s := measuredParts(entrySpeed)
	return uncertain(BallisticPeakSpeedPropagate(v, s, nil))
}

// BallisticPeakSpeedPropagate is the low-level form with the full gradient.
func BallisticPeakSpeedPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(1, ppsCore, values, stdDevs, correlation, []interval{positive}, []string{"entry_speed"})
}

// BallisticPeak is the result of BallisticPeakWithSurface.
type BallisticPeak struct {
	// Reached is true when the peak lies in the air.
	Reached bool
	// Density in kg/m^3, Speed in m/s and Deceleration in m/s^2 where the deceleration is largest above the surface.
	Density, Speed, Deceleration float64
}

// BallisticPeakWithSurface gives the largest deceleration of a ballistic entry that ends at a surface
// with the given density (kg/m^3, 0 or more). When the peak density is above the surface density the
// peak is not reached: Reached is false and the values are those at the surface. Plain form only.
func BallisticPeakWithSurface(entrySpeed, entryAngle, surfaceDensity, scaleHeight, ballisticCoefficient float64) (BallisticPeak, error) {
	if err := check(surfaceDensity, nonNegative, "surface_density"); err != nil {
		return BallisticPeak{}, err
	}
	peakDensity, err := plain(ppdCore, ballisticCoefficient, entryAngle, scaleHeight)
	if err != nil {
		return BallisticPeak{}, err
	}
	if peakDensity <= surfaceDensity {
		a, err := plain(pdCore, entrySpeed, entryAngle, scaleHeight)
		if err != nil {
			return BallisticPeak{}, err
		}
		sp, err := plain(ppsCore, entrySpeed)
		if err != nil {
			return BallisticPeak{}, err
		}
		return BallisticPeak{Reached: true, Density: peakDensity, Speed: sp, Deceleration: a}, nil
	}
	sp, err := plain(besCore, entrySpeed, entryAngle, surfaceDensity, scaleHeight, ballisticCoefficient)
	if err != nil {
		return BallisticPeak{}, err
	}
	return BallisticPeak{Density: surfaceDensity, Speed: sp,
		Deceleration: surfaceDensity * sp * sp / (2 * ballisticCoefficient)}, nil
}

// ---- e. Equilibrium glide ----

func gsCore(v []float64) (float64, []float64, float64, error) {
	r, g, rho, beta, ld, bank := v[0], v[1], v[2], v[3], v[4], v[5]
	if err := checkAll(argCheck{r, positive, "radius"}, argCheck{g, positive, "gravity"},
		argCheck{rho, nonNegative, "density"}, argCheck{beta, positive, "ballistic_coefficient"},
		argCheck{ld, nonNegative, "ld"}, argCheck{bank, bankRange, "bank"}); err != nil {
		return 0, nil, 0, err
	}
	cb, sb := math.Cos(bank), math.Sin(bank)
	k := rho * r * ld * cb / (2 * beta)
	d := 1 + k
	if d <= 0 {
		return 0, nil, 0, &Error{Kind: KindOutOfRange, Argument: "bank"}
	}
	speed, err := finite(math.Sqrt(g*r/d), "radius")
	if err != nil {
		return 0, nil, 0, err
	}
	half := speed / (2 * d)
	return speed, []float64{
		speed / (2 * r * d),
		speed / (2 * g),
		-half * r * ld * cb / (2 * beta),
		half * k / beta,
		-half * rho * r * cb / (2 * beta),
		half * rho * r * ld * sb / (2 * beta),
	}, 0, nil
}

// GlideSpeed gives the speed of an equilibrium glide, sqrt(g r / (1 + rho r ld cos(sigma) / (2 beta)))
// in m/s: radius from the planet centre in m, gravity in m/s^2, density in kg/m^3 (0 or more),
// ballistic coefficient in kg/m^2, lift-to-drag ratio (0 or more) and bank in rad (-pi to pi).
func GlideSpeed(radius, gravity, density, ballisticCoefficient, ld, bank float64) (float64, error) {
	return plain(gsCore, radius, gravity, density, ballisticCoefficient, ld, bank)
}

// GlideSpeedU is GlideSpeed with one Measured for each input.
func GlideSpeedU(radius, gravity, density, ballisticCoefficient, ld, bank Measured) (Uncertain, error) {
	v, s := measuredParts(radius, gravity, density, ballisticCoefficient, ld, bank)
	return uncertain(GlideSpeedPropagate(v, s, nil))
}

// GlideSpeedPropagate is the low-level form with correlated inputs and the full gradient.
func GlideSpeedPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(6, gsCore, values, stdDevs, correlation,
		[]interval{positive, positive, nonNegative, positive, nonNegative, bankRange},
		[]string{"radius", "gravity", "density", "ballistic_coefficient", "ld", "bank"})
}

func grCore(v []float64) (float64, []float64, float64, error) {
	r, g, speed, ld := v[0], v[1], v[2], v[3]
	if err := checkAll(argCheck{r, positive, "radius"}, argCheck{g, positive, "gravity"},
		argCheck{speed, positive, "speed"}, argCheck{ld, nonNegative, "ld"}); err != nil {
		return 0, nil, 0, err
	}
	x := speed * speed / (g * r)
	if x >= 1 {
		return 0, nil, 0, &Error{Kind: KindOutOfRange, Argument: "speed"}
	}
	l := -math.Log1p(-x)
	rng, err := finite(0.5*r*ld*l, "speed")
	if err != nil {
		return 0, nil, 0, err
	}
	q := 1 - x
	return rng, []float64{
		rng/r - ld*x/(2*q),
		-0.5 * r * ld * x / (g * q),
		r * ld * x / (speed * q),
		0.5 * r * l,
	}, 0, nil
}

// GlideRange gives the range of an equilibrium glide, (r/2) ld ln(1 / (1 - V^2/(g r))) in m: radius
// in m, gravity in m/s^2, speed in m/s with V^2 < g r, and lift-to-drag ratio (0 or more).
func GlideRange(radius, gravity, speed, ld float64) (float64, error) {
	return plain(grCore, radius, gravity, speed, ld)
}

// GlideRangeU is GlideRange with one Measured for each input.
func GlideRangeU(radius, gravity, speed, ld Measured) (Uncertain, error) {
	v, s := measuredParts(radius, gravity, speed, ld)
	return uncertain(GlideRangePropagate(v, s, nil))
}

// GlideRangePropagate is the low-level form with correlated inputs and the full gradient.
func GlideRangePropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(4, grCore, values, stdDevs, correlation,
		[]interval{positive, positive, positive, nonNegative}, []string{"radius", "gravity", "speed", "ld"})
}

// ---- f. Equations of motion ----

func entryRates(state [4]float64, rho, beta, ld, bank, mu float64) [4]float64 {
	r, v, ga := state[0], state[2], state[3]
	s, c := math.Sin(ga), math.Cos(ga)
	return [4]float64{
		v * s,
		v * c / r,
		-rho*v*v/(2*beta) - mu/(r*r)*s,
		rho*v*ld*math.Cos(bank)/(2*beta) - (mu/(r*r*v)-v/r)*c,
	}
}

// EntryRates gives the rates of the planar equations of motion for the state (r, theta, V, g_a): r in
// m (above 0), the angle along the ground in rad, speed in m/s (above 0) and flight path angle in rad.
// Other inputs: density in kg/m^3 (0 or more), ballistic coefficient in kg/m^2, lift-to-drag ratio (0 or
// more), bank in rad and mu in m^3/s^2 (above 0). The result is the four rates in the order of the state.
func EntryRates(state [4]float64, density, ballisticCoefficient, ld, bank, mu float64) ([4]float64, error) {
	if err := checkAll(argCheck{state[0], positive, "state"}, argCheck{state[2], positive, "state"},
		argCheck{state[3], anyValue, "state"}, argCheck{density, nonNegative, "density"},
		argCheck{ballisticCoefficient, positive, "ballistic_coefficient"}, argCheck{ld, nonNegative, "ld"},
		argCheck{bank, anyValue, "bank"}, argCheck{mu, positive, "mu"}); err != nil {
		return [4]float64{}, err
	}
	out := entryRates(state, density, ballisticCoefficient, ld, bank, mu)
	for _, x := range out {
		if _, err := finite(x, "state"); err != nil {
			return [4]float64{}, err
		}
	}
	return out, nil
}

// ---- g. Integrator ----

// EntryModel is the planet, the atmosphere and the vehicle of IntegrateEntry.
type EntryModel struct {
	Mu                   float64 // gravitational parameter, m^3/s^2 (above 0)
	PlanetRadius         float64 // radius of the surface, m (above 0)
	SurfaceDensity       float64 // density at the surface, kg/m^3 (0 or more)
	ScaleHeight          float64 // m (above 0)
	BallisticCoefficient float64 // kg/m^2 (above 0)
	LD                   float64 // lift-to-drag ratio (0 or more)
	Bank                 float64 // rad
}

func (m EntryModel) validate() error {
	return checkAll(argCheck{m.Mu, positive, "mu"}, argCheck{m.PlanetRadius, positive, "planet_radius"},
		argCheck{m.SurfaceDensity, nonNegative, "surface_density"}, argCheck{m.ScaleHeight, positive, "scale_height"},
		argCheck{m.BallisticCoefficient, positive, "ballistic_coefficient"}, argCheck{m.LD, nonNegative, "ld"},
		argCheck{m.Bank, anyValue, "bank"})
}

func (m EntryModel) density(r float64) float64 {
	return m.SurfaceDensity * math.Exp(-(r-m.PlanetRadius)/m.ScaleHeight)
}

func (m EntryModel) rates(s [4]float64) [4]float64 {
	return entryRates(s, m.density(s[0]), m.BallisticCoefficient, m.LD, m.Bank, m.Mu)
}

// EndReason tells why IntegrateEntry stopped.
type EndReason int

// The reasons of EndReason.
const (
	// EndGround: the distance from the centre fell to the planet radius or below.
	EndGround EndReason = iota
	// EndLeftAtmosphere: the height rose above the top of the atmosphere with a positive flight path angle.
	EndLeftAtmosphere
	// EndStepLimit: max_steps steps were done.
	EndStepLimit
)

// EntryOutcome is the result of IntegrateEntry.
type EntryOutcome struct {
	Reason                    EndReason
	Steps                     uint32
	Time                      float64    // time of the end state, s
	State                     [4]float64 // (r, theta, V, g_a) after the last step
	Stored                    int        // rows written to the path buffer
	PeakDeceleration          float64    // largest rho V^2/(2 beta) at a step point, m/s^2
	PeakDecelerationHeight    float64    // height of that point, m
	PeakDynamicPressure       float64    // largest rho V^2/2 at a step point, Pa
	PeakDynamicPressureHeight float64    // height of that point, m
}

func axpy(y, k [4]float64, h float64) [4]float64 {
	return [4]float64{y[0] + h*k[0], y[1] + h*k[1], y[2] + h*k[2], y[3] + h*k[3]}
}

// IntegrateEntry integrates the planar entry with a fixed step of the Runge-Kutta method of order 4
// (density rho_0 exp(-h/H)). start is the state (r, theta, V, g_a); step is the time step in s (above
// 0); maxSteps is at least 1; topHeight is the height in m above which a rising path has left the
// atmosphere. The caller gives the buffer path: the rows (t, r, theta, V, g_a) of the start and of each
// storeEvery-th step are written until the buffer is full (storeEvery at least 1). The peaks are taken
// at the step points. Plain form only.
func IntegrateEntry(model EntryModel, start [4]float64, step float64, maxSteps uint32, topHeight float64,
	storeEvery uint32, path [][5]float64) (EntryOutcome, error) {
	if err := model.validate(); err != nil {
		return EntryOutcome{}, err
	}
	if err := checkAll(argCheck{step, positive, "step"}, argCheck{topHeight, positive, "top_height"}); err != nil {
		return EntryOutcome{}, err
	}
	if maxSteps == 0 {
		return EntryOutcome{}, &Error{Kind: KindOutOfRange, Argument: "max_steps"}
	}
	if storeEvery == 0 {
		return EntryOutcome{}, &Error{Kind: KindOutOfRange, Argument: "store_every"}
	}
	if err := checkAll(argCheck{start[0], positive, "start"}, argCheck{start[2], positive, "start"},
		argCheck{start[1], anyValue, "start"}, argCheck{start[3], anyValue, "start"}); err != nil {
		return EntryOutcome{}, err
	}
	bigR := model.PlanetRadius
	y := start
	out := EntryOutcome{Reason: EndStepLimit, State: y,
		PeakDecelerationHeight: y[0] - bigR, PeakDynamicPressureHeight: y[0] - bigR}
	record := func(y [4]float64) {
		q := 0.5 * model.density(y[0]) * y[2] * y[2]
		a := q / model.BallisticCoefficient
		if a > out.PeakDeceleration {
			out.PeakDeceleration = a
			out.PeakDecelerationHeight = y[0] - bigR
		}
		if q > out.PeakDynamicPressure {
			out.PeakDynamicPressure = q
			out.PeakDynamicPressureHeight = y[0] - bigR
		}
	}
	store := func(t float64, y [4]float64) {
		if out.Stored < len(path) {
			path[out.Stored] = [5]float64{t, y[0], y[1], y[2], y[3]}
			out.Stored++
		}
	}
	record(y)
	store(0, y)
	for n := uint32(1); n <= maxSteps; n++ {
		k1 := model.rates(y)
		k2 := model.rates(axpy(y, k1, 0.5*step))
		k3 := model.rates(axpy(y, k2, 0.5*step))
		k4 := model.rates(axpy(y, k3, step))
		for i := 0; i < 4; i++ {
			y[i] += step / 6 * (k1[i] + 2*k2[i] + 2*k3[i] + k4[i])
		}
		t := float64(n) * step
		for _, x := range y {
			if _, err := finite(x, "state"); err != nil {
				return EntryOutcome{}, err
			}
		}
		out.Steps, out.Time, out.State = n, t, y
		record(y)
		if n%storeEvery == 0 {
			store(t, y)
		}
		if y[0] <= bigR {
			out.Reason = EndGround
			break
		}
		if y[0]-bigR > topHeight && y[3] > 0 {
			out.Reason = EndLeftAtmosphere
			break
		}
		if y[2] <= 0 {
			return EntryOutcome{}, &Error{Kind: KindOutOfRange, Argument: "start"}
		}
	}
	return out, nil
}

// ---- h. Corridor ----

// Corridor holds the limits of the entry corridor, flight path angles in rad (negative below the horizon).
type Corridor struct {
	Steepest   float64 // the steepest angle whose peak deceleration stays at or below the limit
	Shallowest float64 // the shallowest angle that does not leave the atmosphere again
}

// CorridorSearch holds the settings of the numerical part of EntryCorridor.
type CorridorSearch struct {
	EntrySpeed        float64    // m/s at the top of the atmosphere
	TopHeight         float64    // m: the entry starts here
	Step              float64    // time step of the integrator, s
	MaxSteps          uint32     // step limit of each integration
	DecelerationLimit float64    // m/s^2
	SteepBracket      [2]float64 // an angle that stays below the limit, then a steeper one that exceeds it
	ShallowBracket    [2]float64 // an angle that leaves the atmosphere, then a steeper one that does not
	Tolerance         float64    // rad, width of the bracket at which each bisection stops (above 0)
}

func bisect(a, b, tol float64, pred func(float64) (bool, error)) (float64, error) {
	for n := 0; math.Abs(a-b) > tol && n < 200; n++ {
		m := (a + b) / 2
		hit, err := pred(m)
		if err != nil {
			return 0, err
		}
		if hit {
			b = m
		} else {
			a = m
		}
	}
	return a, nil
}

// EntryCorridor finds the entry corridor by bisection on IntegrateEntry. The steep limit is the steepest
// angle whose peak deceleration is at most the limit; the shallow limit is the shallowest angle for which
// the path does not leave the atmosphere again. Each angle lies on the safe side of the last bracket.
// Plain form only.
func EntryCorridor(model EntryModel, search CorridorSearch) (Corridor, error) {
	list := []argCheck{{search.Tolerance, positive, "tolerance"},
		{search.DecelerationLimit, positive, "deceleration_limit"}, {search.EntrySpeed, positive, "entry_speed"}}
	for _, a := range search.SteepBracket {
		list = append(list, argCheck{a, entryAngle, "steep_bracket"})
	}
	for _, a := range search.ShallowBracket {
		list = append(list, argCheck{a, entryAngle, "shallow_bracket"})
	}
	if err := checkAll(list...); err != nil {
		return Corridor{}, err
	}
	run := func(angle float64) (EntryOutcome, error) {
		start := [4]float64{model.PlanetRadius + search.TopHeight, 0, search.EntrySpeed, angle}
		return IntegrateEntry(model, start, search.Step, search.MaxSteps, search.TopHeight, 1, nil)
	}
	exceeds := func(angle float64) (bool, error) {
		o, err := run(angle)
		return o.PeakDeceleration > search.DecelerationLimit, err
	}
	skips := func(angle float64) (bool, error) {
		o, err := run(angle)
		return o.Reason == EndLeftAtmosphere, err
	}
	s0, s1 := search.SteepBracket[0], search.SteepBracket[1]
	bad := s1 >= s0
	if !bad {
		e0, err := exceeds(s0)
		if err != nil {
			return Corridor{}, err
		}
		bad = e0
	}
	if !bad {
		e1, err := exceeds(s1)
		if err != nil {
			return Corridor{}, err
		}
		bad = !e1
	}
	if bad {
		return Corridor{}, &Error{Kind: KindOutOfRange, Argument: "steep_bracket"}
	}
	h0, h1 := search.ShallowBracket[0], search.ShallowBracket[1]
	bad = h1 >= h0
	if !bad {
		k0, err := skips(h0)
		if err != nil {
			return Corridor{}, err
		}
		bad = !k0
	}
	if !bad {
		k1, err := skips(h1)
		if err != nil {
			return Corridor{}, err
		}
		bad = k1
	}
	if bad {
		return Corridor{}, &Error{Kind: KindOutOfRange, Argument: "shallow_bracket"}
	}
	steepest, err := bisect(s0, s1, search.Tolerance, exceeds)
	if err != nil {
		return Corridor{}, err
	}
	shallowest, err := bisect(h1, h0, search.Tolerance, skips)
	if err != nil {
		return Corridor{}, err
	}
	if shallowest < steepest {
		return Corridor{}, &Error{Kind: KindOutOfRange, Argument: "deceleration_limit"}
	}
	return Corridor{Steepest: steepest, Shallowest: shallowest}, nil
}

// BallisticEntrySpeedBatch writes one BallisticEntrySpeed result per element into out.
// Inputs must have the length of out; invalid elements become NaN and the first error is returned.
// Use disjoint slices or identical input and output slices; shifted overlaps are not supported.
func BallisticEntrySpeedBatch(entrySpeed, entryAngle, density, scaleHeight, ballisticCoefficient []float64, out []float64) error {
	return runBatch(out, []batchInput{{"entry_speed", entrySpeed}, {"entry_angle", entryAngle}, {"density", density}, {"scale_height", scaleHeight}, {"ballistic_coefficient", ballisticCoefficient}}, func(i int) (float64, error) {
		return BallisticEntrySpeed(entrySpeed[i], entryAngle[i], density[i], scaleHeight[i], ballisticCoefficient[i])
	})
}
