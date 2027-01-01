package edl

import "math"

// Stagnation-point heating, wall temperature and first heat shield estimates.
// Units are SI (m, kg, s, Pa, W/m^2, J/kg, K). The relations are for one point (the stagnation
// point), a cold wall and gas in equilibrium. The coefficient sets come from
// spec/calibrations/shipped.tsv (go/calibrations_gen.go); they are arguments of the functions.

// atm is one standard atmosphere in Pa (exact).
const atm = 101325.0

// sumTolerance is the largest distance of the sum of the mass fractions from 1.
const sumTolerance = 1e-9

// stepFraction: a step of the value at the seam of at most this fraction of the standard
// deviation is not a step.
const stepFraction = 0.01

func sq(x float64) float64 { return x * x }

// ConvectiveForm says which form the coefficient of a ConvectiveSet has.
type ConvectiveForm int

// The forms of the coefficient of a convective heating relation.
const (
	// FormDirect: k of q = k sqrt(rho/R_n) V^3 in SI units.
	FormDirect ConvectiveForm = iota + 1
	// FormEnthalpy: K of q = K sqrt(p_s/R_n) (h_s - h_w) with p_s in atm.
	FormEnthalpy
)

// ConvectiveSet is the coefficient of a convective heating relation for one gas or gas mixture.
type ConvectiveSet struct {
	Key         string
	Citation    string
	Form        ConvectiveForm
	Coefficient Measured
}

// EnthalpyConvectiveSet makes a set of the form FormEnthalpy (for example a mixture from MixtureCoefficient).
func EnthalpyConvectiveSet(key string, coefficient Measured) ConvectiveSet {
	return ConvectiveSet{Key: key, Citation: "caller", Form: FormEnthalpy, Coefficient: coefficient}
}

// K gives the coefficient k of the form with the speed, in SI units. A set of the form FormEnthalpy
// gives k = K / (2 sqrt(101325)); this step is an approximation.
func (s ConvectiveSet) K() Measured {
	if s.Form == FormDirect {
		return s.Coefficient
	}
	d := 2 * math.Sqrt(atm)
	return Measured{Value: s.Coefficient.Value / d, StdDev: s.Coefficient.StdDev / d}
}

// ConvectiveSetKeys lists the keys of the shipped convective sets.
var ConvectiveSetKeys = []string{"sutton_graves_mars", "tr_r376_n2", "tr_r376_o2", "tr_r376_h2", "tr_r376_he",
	"tr_r376_ne", "tr_r376_ar", "tr_r376_co2", "tr_r376_nh3", "tr_r376_ch4", "tr_r376_air"}

// ConvectiveSetByKey finds a shipped convective set by key.
func ConvectiveSetByKey(key string) (ConvectiveSet, bool) {
	for _, k := range ConvectiveSetKeys {
		if k != key {
			continue
		}
		sh := shippedSets[key]
		form := FormEnthalpy
		if key == "sutton_graves_mars" {
			form = FormDirect
		}
		return ConvectiveSet{Key: key, Citation: sh.Source, Form: form, Coefficient: sh.Coeff["coefficient"]}, true
	}
	return ConvectiveSet{}, false
}

func mustConvective(key string) ConvectiveSet {
	s, _ := ConvectiveSetByKey(key)
	return s
}

// The shipped convective sets (NASA TR R-376 Table II and Sutton and Graves for Mars).
var (
	SuttonGravesMars = mustConvective("sutton_graves_mars")
	TrR376N2         = mustConvective("tr_r376_n2")
	TrR376O2         = mustConvective("tr_r376_o2")
	TrR376H2         = mustConvective("tr_r376_h2")
	TrR376He         = mustConvective("tr_r376_he")
	TrR376Ne         = mustConvective("tr_r376_ne")
	TrR376Ar         = mustConvective("tr_r376_ar")
	TrR376CO2        = mustConvective("tr_r376_co2")
	TrR376NH3        = mustConvective("tr_r376_nh3")
	TrR376CH4        = mustConvective("tr_r376_ch4")
	TrR376Air        = mustConvective("tr_r376_air")
)

// MixturePart is a set of the form FormEnthalpy and its mass fraction in a gas mixture.
type MixturePart struct {
	Set      ConvectiveSet
	Fraction float64
}

// MixtureCoefficient gives the heat transfer coefficient K of a gas mixture from the base gases:
// 1/K^2 = sum c_i / K_i^2 (NASA TR R-376 Eq. 44). The fractions are above 0 and add to 1 (to 1e-9).
// The standard deviation follows from independent base coefficients. Error: OutOfRange for
// "parts" (a fraction not in (0, 1], fractions that do not add to 1, an empty list, or a set of the form FormDirect).
func MixtureCoefficient(parts []MixturePart) (Measured, error) {
	bad := &Error{Kind: KindOutOfRange, Argument: "parts"}
	if len(parts) == 0 {
		return Measured{}, bad
	}
	total, s := 0.0, 0.0
	for _, p := range parts {
		if p.Set.Form != FormEnthalpy || !positive.contains(p.Set.Coefficient.Value) {
			return Measured{}, bad
		}
		if !isFinite(p.Fraction) || p.Fraction <= 0 || p.Fraction > 1 {
			return Measured{}, bad
		}
		total += p.Fraction
		s += p.Fraction / sq(p.Set.Coefficient.Value)
	}
	if math.Abs(total-1) > sumTolerance {
		return Measured{}, bad
	}
	k := 1 / math.Sqrt(s)
	variance := 0.0
	for _, p := range parts {
		ki := p.Set.Coefficient.Value
		d := k * k * k * p.Fraction / (ki * ki * ki)
		variance += sq(d * p.Set.Coefficient.StdDev)
	}
	return Measured{Value: k, StdDev: math.Sqrt(variance)}, nil
}

// FayRiddellSet holds the coefficients of the Fay and Riddell relation: the constant and the four exponents.
type FayRiddellSet struct {
	Key, Citation                                                           string
	Coefficient, PrandtlExponent, WallExponent, EdgeExponent, LewisExponent Measured
}

// VenusSet holds the coefficients of the radiative relation for Venus, q = a V^b rho^e_rho R_n^e_r,
// in two speed ranges.
type VenusSet struct {
	Key, Citation                   string
	AHigh, BHigh, ALow, BLow        Measured
	DensityExponent, RadiusExponent Measured
	SeamSpeed, MaxSpeed             float64
	MinNoseRadius, MaxNoseRadius    float64
}

func shipped(key string) shippedSet { return shippedSets[key] }

// FayRiddell1958 is Fay and Riddell 1958 as stated in NASA NTRS 20200002354, Eq. (1).
var FayRiddell1958 = func() FayRiddellSet {
	s := shipped("fay_riddell_1958")
	return FayRiddellSet{Key: "fay_riddell_1958", Citation: s.Source, Coefficient: s.Coeff["coefficient"],
		PrandtlExponent: s.Coeff["prandtl_exponent"], WallExponent: s.Coeff["wall_exponent"],
		EdgeExponent: s.Coeff["edge_exponent"], LewisExponent: s.Coeff["lewis_exponent"]}
}()

// VenusRadiative is the radiative heating at the stagnation point for 96.5 % CO2 and 3.5 % N2,
// NASA NTRS 20120001655, Eq. (2a) and (2b). The two parts do not meet exactly at the seam speed.
var VenusRadiative = func() VenusSet {
	s := shipped("venus_radiative")
	c := s.Coeff
	return VenusSet{Key: "venus_radiative", Citation: s.Source, AHigh: c["a_high"], BHigh: c["b_high"],
		ALow: c["a_low"], BLow: c["b_low"], DensityExponent: c["density_exponent"],
		RadiusExponent: c["radius_exponent"], SeamSpeed: c["seam_speed"].Value,
		MaxSpeed: c["valid_max.speed"].Value, MinNoseRadius: c["valid_min.nose_radius"].Value,
		MaxNoseRadius: c["valid_max.nose_radius"].Value}
}()

func validMeasured(x Measured) bool {
	return isFinite(x.Value) && isFinite(x.StdDev) && x.StdDev >= 0
}

type core func(v []float64) (value float64, gradient []float64, extra float64, err error)

// propagateCore is the shared body of the Propagate forms: the core, the shape, then propagate.
func propagateCore(n int, c core, values, stdDevs []float64, correlation [][]float64, ranges []interval, names []string) (Propagated, error) {
	if err := shape(n, values, stdDevs, correlation); err != nil {
		return Propagated{}, err
	}
	value, gradient, extra, err := c(values)
	if err != nil {
		return Propagated{}, err
	}
	return propagate(value, gradient, values, stdDevs, correlation, ranges, names, extra)
}

func plain(c core, values ...float64) (float64, error) {
	v, _, _, err := c(values)
	return v, err
}

func uncertain(p Propagated, err error) (Uncertain, error) { return p.Output, err }

// ---- a. Convective heat flux (form with the speed) ----

func convCore(set ConvectiveSet) core {
	return func(v []float64) (float64, []float64, float64, error) {
		rho, speed, rn := v[0], v[1], v[2]
		for _, a := range []struct {
			v float64
			n string
		}{{rho, "density"}, {speed, "speed"}, {rn, "nose_radius"}} {
			if err := check(a.v, positive, a.n); err != nil {
				return 0, nil, 0, err
			}
		}
		k := set.K()
		if !positive.contains(k.Value) || !isFinite(k.StdDev) || k.StdDev < 0 {
			return 0, nil, 0, &Error{Kind: KindBadSetting, Argument: "coefficient"}
		}
		q, err := finite(k.Value*math.Sqrt(rho/rn)*speed*speed*speed, "speed")
		if err != nil {
			return 0, nil, 0, err
		}
		extra := sq(q / k.Value * k.StdDev)
		return q, []float64{q / (2 * rho), 3 * q / speed, -q / (2 * rn)}, extra, nil
	}
}

// ConvectiveHeatFlux gives the convective heat flux at the stagnation point, q = k sqrt(rho/R_n) V^3
// in W/m^2, with the coefficient of the set. Inputs: density in kg/m^3, speed in m/s, nose radius in m
// (each above 0). A set of the form FormEnthalpy gives k from K with p_s = rho V^2, h_s = V^2/2,
// h_w = 0 (an approximation). The relation is for a cold wall, one point and gas in equilibrium.
func ConvectiveHeatFlux(density, speed, noseRadius float64, set ConvectiveSet) (float64, error) {
	return plain(convCore(set), density, speed, noseRadius)
}

// ConvectiveHeatFluxU is ConvectiveHeatFlux with one Measured for each input.
func ConvectiveHeatFluxU(set ConvectiveSet, density, speed, noseRadius Measured) (Uncertain, error) {
	v, s := measuredParts(density, speed, noseRadius)
	return uncertain(ConvectiveHeatFluxPropagate(set, v, s, nil))
}

// ConvectiveHeatFluxPropagate is the low-level form: values and standard deviations in the order of
// the plain call, an optional correlation matrix (nil for none) and the full gradient.
func ConvectiveHeatFluxPropagate(set ConvectiveSet, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(3, convCore(set), values, stdDevs, correlation,
		[]interval{positive, positive, positive}, []string{"density", "speed", "nose_radius"})
}

// ---- a2. Convective heat flux in the form of NASA TR R-376 ----

func convEnthalpyCore(set ConvectiveSet) core {
	return func(v []float64) (float64, []float64, float64, error) {
		ps, rn, hs, hw := v[0], v[1], v[2], v[3]
		if err := check(ps, positive, "stagnation_pressure"); err != nil {
			return 0, nil, 0, err
		}
		if err := check(rn, positive, "nose_radius"); err != nil {
			return 0, nil, 0, err
		}
		if err := check(hw, nonNegative, "wall_enthalpy"); err != nil {
			return 0, nil, 0, err
		}
		if err := check(hs, open(hw, inf), "stagnation_enthalpy"); err != nil {
			return 0, nil, 0, err
		}
		if set.Form != FormEnthalpy {
			return 0, nil, 0, &Error{Kind: KindOutOfRange, Argument: "set"}
		}
		kk := set.Coefficient
		if !positive.contains(kk.Value) || !isFinite(kk.StdDev) || kk.StdDev < 0 {
			return 0, nil, 0, &Error{Kind: KindBadSetting, Argument: "coefficient"}
		}
		f := kk.Value * math.Sqrt(ps/atm/rn)
		q, err := finite(f*(hs-hw), "stagnation_pressure")
		if err != nil {
			return 0, nil, 0, err
		}
		extra := sq(q / kk.Value * kk.StdDev)
		return q, []float64{q / (2 * ps), -q / (2 * rn), f, -f}, extra, nil
	}
}

// ConvectiveHeatFluxEnthalpy gives the convective heat flux in the form of NASA TR R-376,
// q = K sqrt(p_s/R_n) (h_s - h_w) in W/m^2, with p_s in atm inside the formula (the argument is in Pa).
// Inputs: stagnation pressure in Pa, nose radius in m, stagnation and wall enthalpy in J/kg with
// 0 <= h_w < h_s. The set must have the form FormEnthalpy.
func ConvectiveHeatFluxEnthalpy(stagnationPressure, noseRadius, stagnationEnthalpy, wallEnthalpy float64, set ConvectiveSet) (float64, error) {
	return plain(convEnthalpyCore(set), stagnationPressure, noseRadius, stagnationEnthalpy, wallEnthalpy)
}

// ConvectiveHeatFluxEnthalpyU is ConvectiveHeatFluxEnthalpy with one Measured for each input.
func ConvectiveHeatFluxEnthalpyU(set ConvectiveSet, stagnationPressure, noseRadius, stagnationEnthalpy, wallEnthalpy Measured) (Uncertain, error) {
	v, s := measuredParts(stagnationPressure, noseRadius, stagnationEnthalpy, wallEnthalpy)
	return uncertain(ConvectiveHeatFluxEnthalpyPropagate(set, v, s, nil))
}

// ConvectiveHeatFluxEnthalpyPropagate is the low-level form with correlated inputs and the full gradient.
func ConvectiveHeatFluxEnthalpyPropagate(set ConvectiveSet, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(4, convEnthalpyCore(set), values, stdDevs, correlation,
		[]interval{positive, positive, open(0, inf), nonNegative},
		[]string{"stagnation_pressure", "nose_radius", "stagnation_enthalpy", "wall_enthalpy"})
}

// ---- b. Newtonian velocity gradient and Fay and Riddell ----

func gradCore(v []float64) (float64, []float64, float64, error) {
	rn, pe, pinf, rho := v[0], v[1], v[2], v[3]
	if err := check(rn, positive, "nose_radius"); err != nil {
		return 0, nil, 0, err
	}
	if err := check(pinf, nonNegative, "p_inf"); err != nil {
		return 0, nil, 0, err
	}
	if err := check(pe, open(pinf, inf), "p_e"); err != nil {
		return 0, nil, 0, err
	}
	if err := check(rho, positive, "rho_e"); err != nil {
		return 0, nil, 0, err
	}
	g, err := finite(math.Sqrt(2*(pe-pinf)/rho)/rn, "p_e")
	if err != nil {
		return 0, nil, 0, err
	}
	d := g / (2 * (pe - pinf))
	return g, []float64{-g / rn, d, -d, -g / (2 * rho)}, 0, nil
}

// NewtonianVelocityGradient gives the Newtonian velocity gradient at the stagnation point,
// (1/R_n) sqrt(2 (p_e - p_inf)/rho_e) in 1/s. Inputs: nose radius in m, p_e (stagnation pressure) and
// p_inf in Pa with p_e > p_inf >= 0, rho_e in kg/m^3.
func NewtonianVelocityGradient(noseRadius, pE, pInf, rhoE float64) (float64, error) {
	return plain(gradCore, noseRadius, pE, pInf, rhoE)
}

// NewtonianVelocityGradientU is NewtonianVelocityGradient with one Measured for each input.
func NewtonianVelocityGradientU(noseRadius, pE, pInf, rhoE Measured) (Uncertain, error) {
	v, s := measuredParts(noseRadius, pE, pInf, rhoE)
	return uncertain(NewtonianVelocityGradientPropagate(v, s, nil))
}

// NewtonianVelocityGradientPropagate is the low-level form with correlated inputs and the full gradient.
func NewtonianVelocityGradientPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(4, gradCore, values, stdDevs, correlation,
		[]interval{positive, positive, nonNegative, positive}, []string{"nose_radius", "p_e", "p_inf", "rho_e"})
}

func frCore(set FayRiddellSet) core {
	return func(v []float64) (float64, []float64, float64, error) {
		rhoE, muE, rhoW, muW, hE, hW, hD, pr, le, du := v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]
		checks := []struct {
			v float64
			r interval
			n string
		}{{rhoE, positive, "rho_e"}, {muE, positive, "mu_e"}, {rhoW, positive, "rho_w"}, {muW, positive, "mu_w"},
			{hW, nonNegative, "h_w"}, {hE, open(hW, inf), "h_e"}, {hD, nonNegative, "h_dissociation"},
			{pr, positive, "prandtl"}, {le, positive, "lewis"}, {du, positive, "velocity_gradient"}}
		for _, c := range checks {
			if err := check(c.v, c.r, c.n); err != nil {
				return 0, nil, 0, err
			}
		}
		c, ep, ew, ee, el := set.Coefficient, set.PrandtlExponent, set.WallExponent, set.EdgeExponent, set.LewisExponent
		for _, x := range []Measured{c, ep, ew, ee, el} {
			if !validMeasured(x) {
				return 0, nil, 0, &Error{Kind: KindBadSetting, Argument: "fay_riddell"}
			}
		}
		if c.Value <= 0 {
			return 0, nil, 0, &Error{Kind: KindBadSetting, Argument: "coefficient"}
		}
		lePow := math.Pow(le, el.Value)
		bracket := 1 + (lePow-1)*hD/hE
		if !isFinite(bracket) || bracket <= 0 {
			return 0, nil, 0, &Error{Kind: KindNotFinite, Argument: "lewis"}
		}
		wall := rhoW * muW
		edge := rhoE * muE
		dh := hE - hW
		q := c.Value * math.Pow(pr, ep.Value) * math.Pow(wall, ew.Value) * math.Pow(edge, ee.Value) * bracket * dh * math.Sqrt(du)
		q, err := finite(q, "rho_e")
		if err != nil {
			return 0, nil, 0, err
		}
		dbDle := el.Value * math.Pow(le, el.Value-1) * hD / hE
		gradient := []float64{
			ee.Value * q / rhoE,
			ee.Value * q / muE,
			ew.Value * q / rhoW,
			ew.Value * q / muW,
			q/dh - q/bracket*(lePow-1)*hD/(hE*hE),
			-q / dh,
			q / bracket * (lePow - 1) / hE,
			ep.Value * q / pr,
			q / bracket * dbDle,
			q / (2 * du),
		}
		dbDexp := math.Log(le) * lePow * hD / hE
		extra := 0.0
		for _, p := range []float64{
			q / c.Value * c.StdDev,
			q * math.Log(pr) * ep.StdDev,
			q * math.Log(wall) * ew.StdDev,
			q * math.Log(edge) * ee.StdDev,
			q / bracket * dbDexp * el.StdDev,
		} {
			extra += p * p
		}
		return q, gradient, extra, nil
	}
}

// FayRiddellHeatFlux gives the laminar convective heat flux at the stagnation point (Fay and Riddell
// 1958) in W/m^2, with the set FayRiddell1958:
// q = C Pr^-0.6 (rho_w mu_w)^0.1 (rho_e mu_e)^0.4 [1 + (Le^0.52 - 1) h_D/h_e] (h_e - h_w) sqrt(du_e/dx).
// Inputs: rho_e and rho_w in kg/m^3, mu_e and mu_w in Pa s, h_e, h_w and h_dissociation in J/kg
// (0 <= h_w < h_e, h_dissociation >= 0), prandtl and lewis (above 0), velocity gradient in 1/s (above 0).
func FayRiddellHeatFlux(rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient float64) (float64, error) {
	return FayRiddellHeatFluxWith(FayRiddell1958, rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient)
}

// FayRiddellHeatFluxWith is FayRiddellHeatFlux with the set of the caller.
func FayRiddellHeatFluxWith(set FayRiddellSet, rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient float64) (float64, error) {
	return plain(frCore(set), rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient)
}

// FayRiddellHeatFluxU is FayRiddellHeatFlux with one Measured for each input, with the set of the caller.
func FayRiddellHeatFluxU(set FayRiddellSet, rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient Measured) (Uncertain, error) {
	v, s := measuredParts(rhoE, muE, rhoW, muW, hE, hW, hDissociation, prandtl, lewis, velocityGradient)
	return uncertain(FayRiddellHeatFluxPropagate(set, v, s, nil))
}

// FayRiddellHeatFluxPropagate is the low-level form with correlated inputs and the full gradient; the
// standard deviations of the coefficients of the set add their parts to the variance.
func FayRiddellHeatFluxPropagate(set FayRiddellSet, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(10, frCore(set), values, stdDevs, correlation,
		[]interval{positive, positive, positive, positive, positive, nonNegative, nonNegative, positive, positive, positive},
		[]string{"rho_e", "mu_e", "rho_w", "mu_w", "h_e", "h_w", "h_dissociation", "prandtl", "lewis", "velocity_gradient"})
}

// ---- c. Radiative heat flux for Venus ----

func venusRanges(set VenusSet) []interval {
	return []interval{positive,
		{lo: 0, hi: set.MaxSpeed, hiClosed: true},
		{lo: set.MinNoseRadius, hi: set.MaxNoseRadius, loClosed: true, hiClosed: true}}
}

func venusBranch(set VenusSet, v []float64, high bool) (float64, []float64, float64, error) {
	rho, speed, rn := v[0], v[1], v[2]
	r := venusRanges(set)
	if err := check(rho, r[0], "density"); err != nil {
		return 0, nil, 0, err
	}
	if err := check(speed, r[1], "speed"); err != nil {
		return 0, nil, 0, err
	}
	if err := check(rn, r[2], "nose_radius"); err != nil {
		return 0, nil, 0, err
	}
	a, b := set.ALow, set.BLow
	if high {
		a, b = set.AHigh, set.BHigh
	}
	er, es := set.DensityExponent, set.RadiusExponent
	for _, x := range []Measured{a, b, er, es} {
		if !validMeasured(x) {
			return 0, nil, 0, &Error{Kind: KindBadSetting, Argument: "venus_radiative"}
		}
	}
	if a.Value <= 0 {
		return 0, nil, 0, &Error{Kind: KindBadSetting, Argument: "coefficient"}
	}
	q, err := finite(a.Value*math.Pow(speed, b.Value)*math.Pow(rho, er.Value)*math.Pow(rn, es.Value), "speed")
	if err != nil {
		return 0, nil, 0, err
	}
	extra := 0.0
	for _, p := range []float64{q / a.Value * a.StdDev, q * math.Log(speed) * b.StdDev,
		q * math.Log(rho) * er.StdDev, q * math.Log(rn) * es.StdDev} {
		extra += p * p
	}
	return q, []float64{er.Value * q / rho, b.Value * q / speed, es.Value * q / rn}, extra, nil
}

func venusCore(set VenusSet) core {
	return func(v []float64) (float64, []float64, float64, error) {
		return venusBranch(set, v, v[1] >= set.SeamSpeed)
	}
}

// RadiativeHeatFluxVenus gives the radiative heat flux at the stagnation point for Venus
// (96.5 % CO2, 3.5 % N2) in W/m^2, with the set VenusRadiative. Inputs: density in kg/m^3, speed in
// m/s (up to 12000), nose radius in m (0.20 to 0.75).
func RadiativeHeatFluxVenus(density, speed, noseRadius float64) (float64, error) {
	return RadiativeHeatFluxVenusWith(VenusRadiative, density, speed, noseRadius)
}

// RadiativeHeatFluxVenusWith is RadiativeHeatFluxVenus with the set of the caller.
func RadiativeHeatFluxVenusWith(set VenusSet, density, speed, noseRadius float64) (float64, error) {
	return plain(venusCore(set), density, speed, noseRadius)
}

// RadiativeHeatFluxVenusU is RadiativeHeatFluxVenus with one Measured for each input.
func RadiativeHeatFluxVenusU(set VenusSet, density, speed, noseRadius Measured) (Uncertain, error) {
	v, s := measuredParts(density, speed, noseRadius)
	return uncertain(RadiativeHeatFluxVenusPropagate(set, v, s, nil))
}

// RadiativeHeatFluxVenusPropagate is the low-level form with correlated inputs and the full gradient.
// Within 2 standard deviations of the seam speed it takes the larger result of the two parts, with a
// near_limit warning for the speed; it answers ErrUnavailable when the step at the seam is larger than
// 1 % of the standard deviation.
func RadiativeHeatFluxVenusPropagate(set VenusSet, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := shape(3, values, stdDevs, correlation); err != nil {
		return Propagated{}, err
	}
	ranges := venusRanges(set)
	names := []string{"density", "speed", "nose_radius"}
	value, gradient, extra, err := venusCore(set)(values)
	if err != nil {
		return Propagated{}, err
	}
	sdV := stdDevs[1]
	if isFinite(sdV) && sdV > 0 && math.Abs(values[1]-set.SeamSpeed) < 2*sdV {
		at := []float64{values[0], set.SeamSpeed, values[2]}
		hi, _, _, err := venusBranch(set, at, true)
		if err != nil {
			return Propagated{}, err
		}
		lo, _, _, err := venusBranch(set, at, false)
		if err != nil {
			return Propagated{}, err
		}
		step := math.Abs(hi - lo)
		var both [2]Propagated
		for i, high := range []bool{true, false} {
			va, ga, ea, err := venusBranch(set, values, high)
			if err != nil {
				return Propagated{}, err
			}
			if both[i], err = propagate(va, ga, values, stdDevs, correlation, ranges, names, ea); err != nil {
				return Propagated{}, err
			}
		}
		best := both[1]
		if both[0].Output.StdDev >= both[1].Output.StdDev {
			best = both[0]
		}
		if step > stepFraction*best.Output.StdDev {
			return Propagated{}, &UncertainError{Kind: KindUnavailable,
				Reason: "the speed is within 2 standard deviations of the seam of the two parts"}
		}
		best.Output.Warning = &Warning{Kind: WarnNearLimit, Input: "speed"}
		return best, nil
	}
	return propagate(value, gradient, values, stdDevs, correlation, ranges, names, extra)
}

// ---- d. Radiative equilibrium temperature ----

func sigma(s *Settings) (Measured, error) {
	if s == nil {
		d := DefaultSettings()
		s = &d
	}
	m := s.Constants.must("stefan_boltzmann_constant")
	if positive.contains(m.Value) && validMeasured(m) {
		return m, nil
	}
	return Measured{}, &Error{Kind: KindBadSetting, Argument: "constants.stefan_boltzmann_constant"}
}

var emissivityRange = interval{lo: 0, hi: 1, hiClosed: true}

func eqCore(s *Settings) core {
	return func(v []float64) (float64, []float64, float64, error) {
		q, eps := v[0], v[1]
		if err := check(q, positive, "heat_flux"); err != nil {
			return 0, nil, 0, err
		}
		if err := check(eps, emissivityRange, "emissivity"); err != nil {
			return 0, nil, 0, err
		}
		sg, err := sigma(s)
		if err != nil {
			return 0, nil, 0, err
		}
		t, err := finite(math.Sqrt(math.Sqrt(q/(eps*sg.Value))), "heat_flux")
		if err != nil {
			return 0, nil, 0, err
		}
		return t, []float64{t / (4 * q), -t / (4 * eps)}, sq(t / (4 * sg.Value) * sg.StdDev), nil
	}
}

// RadiativeEquilibriumTemperature gives the wall temperature in K where the radiated flux
// emissivity * sigma * T^4 equals the heat flux, with the default settings. Inputs: heat flux in W/m^2
// (above 0), emissivity in (0, 1].
func RadiativeEquilibriumTemperature(heatFlux, emissivity float64) (float64, error) {
	return RadiativeEquilibriumTemperatureWith(nil, heatFlux, emissivity)
}

// RadiativeEquilibriumTemperatureWith is RadiativeEquilibriumTemperature with the settings of the
// caller (nil gives the defaults).
func RadiativeEquilibriumTemperatureWith(s *Settings, heatFlux, emissivity float64) (float64, error) {
	return plain(eqCore(s), heatFlux, emissivity)
}

// RadiativeEquilibriumTemperatureU is RadiativeEquilibriumTemperature with one Measured for each input.
func RadiativeEquilibriumTemperatureU(s *Settings, heatFlux, emissivity Measured) (Uncertain, error) {
	v, sd := measuredParts(heatFlux, emissivity)
	return uncertain(RadiativeEquilibriumTemperaturePropagate(s, v, sd, nil))
}

// RadiativeEquilibriumTemperaturePropagate is the low-level form with correlated inputs and the full gradient.
func RadiativeEquilibriumTemperaturePropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(2, eqCore(s), values, stdDevs, correlation,
		[]interval{positive, emissivityRange}, []string{"heat_flux", "emissivity"})
}

// ---- e. Ablation ----

func massCore(v []float64) (float64, []float64, float64, error) {
	load, qs := v[0], v[1]
	if err := check(load, positive, "heat_load"); err != nil {
		return 0, nil, 0, err
	}
	if err := check(qs, positive, "effective_heat_of_ablation"); err != nil {
		return 0, nil, 0, err
	}
	m, err := finite(load/qs, "heat_load")
	if err != nil {
		return 0, nil, 0, err
	}
	return m, []float64{1 / qs, -m / qs}, 0, nil
}

// AblatedMassPerArea gives the mass that the heat load ablates per area, in kg/m^2: heat load in
// J/m^2 divided by the effective heat of ablation in J/kg (both above 0).
func AblatedMassPerArea(heatLoad, effectiveHeatOfAblation float64) (float64, error) {
	return plain(massCore, heatLoad, effectiveHeatOfAblation)
}

// AblatedMassPerAreaU is AblatedMassPerArea with one Measured for each input.
func AblatedMassPerAreaU(heatLoad, effectiveHeatOfAblation Measured) (Uncertain, error) {
	v, s := measuredParts(heatLoad, effectiveHeatOfAblation)
	return uncertain(AblatedMassPerAreaPropagate(v, s, nil))
}

// AblatedMassPerAreaPropagate is the low-level form with correlated inputs and the full gradient.
func AblatedMassPerAreaPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(2, massCore, values, stdDevs, correlation,
		[]interval{positive, positive}, []string{"heat_load", "effective_heat_of_ablation"})
}

func recCore(v []float64) (float64, []float64, float64, error) {
	if err := check(v[2], positive, "density"); err != nil {
		return 0, nil, 0, err
	}
	m, g, _, err := massCore(v[:2])
	if err != nil {
		return 0, nil, 0, err
	}
	s, err := finite(m/v[2], "heat_load")
	if err != nil {
		return 0, nil, 0, err
	}
	return s, []float64{g[0] / v[2], g[1] / v[2], -s / v[2]}, 0, nil
}

// RecessionDepth gives the depth in m that the ablation removes: ablated mass per area divided by
// the density of the material in kg/m^3.
func RecessionDepth(heatLoad, effectiveHeatOfAblation, density float64) (float64, error) {
	return plain(recCore, heatLoad, effectiveHeatOfAblation, density)
}

// RecessionDepthU is RecessionDepth with one Measured for each input.
func RecessionDepthU(heatLoad, effectiveHeatOfAblation, density Measured) (Uncertain, error) {
	v, s := measuredParts(heatLoad, effectiveHeatOfAblation, density)
	return uncertain(RecessionDepthPropagate(v, s, nil))
}

// RecessionDepthPropagate is the low-level form with correlated inputs and the full gradient.
func RecessionDepthPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(3, recCore, values, stdDevs, correlation,
		[]interval{positive, positive, positive}, []string{"heat_load", "effective_heat_of_ablation", "density"})
}

// ---- f. Shock standoff ----

func standoffCore(v []float64) (float64, []float64, float64, error) {
	mach, a, b := v[0], v[1], v[2]
	if err := check(mach, open(1, inf), "mach"); err != nil {
		return 0, nil, 0, err
	}
	if err := check(a, positive, "a"); err != nil {
		return 0, nil, 0, err
	}
	if err := check(b, open(math.Inf(-1), inf), "b"); err != nil {
		return 0, nil, 0, err
	}
	m2 := mach * mach
	r, err := finite(a*math.Exp(b/m2), "b")
	if err != nil {
		return 0, nil, 0, err
	}
	return r, []float64{-2 * b * r / (m2 * mach), r / a, r / m2}, 0, nil
}

// ShockStandoffRatio gives the ratio of the shock standoff distance to the nose radius,
// a exp(b/M^2), for a Mach number above 1 and the coefficients a (above 0) and b of the caller.
func ShockStandoffRatio(mach, a, b float64) (float64, error) {
	return plain(standoffCore, mach, a, b)
}

// ShockStandoffRatioU is ShockStandoffRatio with one Measured for each input.
func ShockStandoffRatioU(mach, a, b Measured) (Uncertain, error) {
	v, s := measuredParts(mach, a, b)
	return uncertain(ShockStandoffRatioPropagate(v, s, nil))
}

// ShockStandoffRatioPropagate is the low-level form with correlated inputs and the full gradient.
func ShockStandoffRatioPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(3, standoffCore, values, stdDevs, correlation,
		[]interval{open(1, inf), positive, open(math.Inf(-1), inf)}, []string{"mach", "a", "b"})
}

// ConvectiveHeatFluxBatch writes one ConvectiveHeatFlux result per element into out.
// Inputs must have the length of out; invalid elements become NaN and the first error is returned.
// Use disjoint slices or identical input and output slices; shifted overlaps are not supported.
func ConvectiveHeatFluxBatch(density, speed, noseRadius []float64, set ConvectiveSet, out []float64) error {
	return runBatch(out, []batchInput{{"density", density}, {"speed", speed}, {"nose_radius", noseRadius}}, func(i int) (float64, error) {
		return ConvectiveHeatFlux(density[i], speed[i], noseRadius[i], set)
	})
}
