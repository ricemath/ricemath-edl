package edl

import "math"

func descentRateCore(v []float64) (float64, []float64, float64, error) {
	m, g, rho, cds := v[0], v[1], v[2], v[3]
	if err := checkAll(argCheck{m, positive, "mass"}, argCheck{g, positive, "gravity"},
		argCheck{rho, positive, "density"}, argCheck{cds, positive, "drag_area"}); err != nil {
		return 0, nil, 0, err
	}
	r, err := finite(math.Sqrt(2*m*g/(rho*cds)), "mass")
	if err != nil {
		return 0, nil, 0, err
	}
	return r, []float64{r / (2 * m), r / (2 * g), -r / (2 * rho), -r / (2 * cds)}, 0, nil
}

func dragAreaCore(v []float64) (float64, []float64, float64, error) {
	m, g, rho, r := v[0], v[1], v[2], v[3]
	if err := checkAll(argCheck{m, positive, "mass"}, argCheck{g, positive, "gravity"},
		argCheck{rho, positive, "density"}, argCheck{r, positive, "rate"}); err != nil {
		return 0, nil, 0, err
	}
	a, err := finite(2*m*g/(rho*r*r), "mass")
	if err != nil {
		return 0, nil, 0, err
	}
	return a, []float64{a / m, a / g, -a / rho, -2 * a / r}, 0, nil
}

func canopyCore(v []float64) (float64, []float64, float64, error) {
	cds, cd := v[0], v[1]
	if err := checkAll(argCheck{cds, positive, "drag_area"}, argCheck{cd, positive, "drag_coefficient"}); err != nil {
		return 0, nil, 0, err
	}
	d, err := finite(math.Sqrt(4*cds/(math.Pi*cd)), "drag_area")
	if err != nil {
		return 0, nil, 0, err
	}
	return d, []float64{d / (2 * cds), -d / (2 * cd)}, 0, nil
}

func fillingCore(v []float64) (float64, []float64, float64, error) {
	n, d0, speed := v[0], v[1], v[2]
	if err := checkAll(argCheck{n, positive, "fill_constant"}, argCheck{d0, positive, "nominal_diameter"},
		argCheck{speed, positive, "speed"}); err != nil {
		return 0, nil, 0, err
	}
	t, err := finite(n*d0/speed, "fill_constant")
	if err != nil {
		return 0, nil, 0, err
	}
	return t, []float64{t / n, t / d0, -t / speed}, 0, nil
}

func openingLoadCore(v []float64) (float64, []float64, float64, error) {
	q, cds, cx, x1 := v[0], v[1], v[2], v[3]
	if err := checkAll(argCheck{q, positive, "dynamic_pressure"}, argCheck{cds, positive, "drag_area"},
		argCheck{cx, positive, "opening_load_factor"}, argCheck{x1, unitHalfOpen, "load_reduction_factor"}); err != nil {
		return 0, nil, 0, err
	}
	f, err := finite(q*cds*cx*x1, "dynamic_pressure")
	if err != nil {
		return 0, nil, 0, err
	}
	return f, []float64{f / q, f / cds, f / cx, f / x1}, 0, nil
}

var (
	pos4Ranges    = []interval{positive, positive, positive, positive}
	loadRanges    = []interval{positive, positive, positive, unitHalfOpen}
	loadNames     = []string{"dynamic_pressure", "drag_area", "opening_load_factor", "load_reduction_factor"}
	loadGRanges   = []interval{positive, positive, positive, unitHalfOpen, positive}
	loadGNames    = []string{"dynamic_pressure", "drag_area", "opening_load_factor", "load_reduction_factor", "mass"}
	descentNames  = []string{"mass", "gravity", "density", "drag_area"}
	dragAreaNames = []string{"mass", "gravity", "density", "rate"}
	canopyNames   = []string{"drag_area", "drag_coefficient"}
	fillingNames  = []string{"fill_constant", "nominal_diameter", "speed"}
	pos3Ranges    = []interval{positive, positive, positive}
	pos2Ranges    = []interval{positive, positive}
)

// DescentRateU is DescentRate with one Measured for each input.
func DescentRateU(mass, gravity, density, dragArea Measured) (Uncertain, error) {
	v, s := measuredParts(mass, gravity, density, dragArea)
	return uncertain(DescentRatePropagate(v, s, nil))
}

// DescentRatePropagate is the low-level form: values and standard deviations in the order of the plain
// call, an optional correlation matrix (nil for none) and the full gradient.
func DescentRatePropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(4, descentRateCore, values, stdDevs, correlation, pos4Ranges, descentNames)
}

// DragAreaForRateU is DragAreaForRate with one Measured for each input.
func DragAreaForRateU(mass, gravity, density, rate Measured) (Uncertain, error) {
	v, s := measuredParts(mass, gravity, density, rate)
	return uncertain(DragAreaForRatePropagate(v, s, nil))
}

// DragAreaForRatePropagate is the low-level form with correlated inputs and the full gradient.
func DragAreaForRatePropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(4, dragAreaCore, values, stdDevs, correlation, pos4Ranges, dragAreaNames)
}

// CanopyDiameterU is CanopyDiameter with one Measured for each input.
func CanopyDiameterU(dragArea, dragCoefficient Measured) (Uncertain, error) {
	v, s := measuredParts(dragArea, dragCoefficient)
	return uncertain(CanopyDiameterPropagate(v, s, nil))
}

// CanopyDiameterPropagate is the low-level form with correlated inputs and the full gradient.
func CanopyDiameterPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(2, canopyCore, values, stdDevs, correlation, pos2Ranges, canopyNames)
}

// FillingTimeU is FillingTime with one Measured for each input.
func FillingTimeU(fillConstant, nominalDiameter, speed Measured) (Uncertain, error) {
	v, s := measuredParts(fillConstant, nominalDiameter, speed)
	return uncertain(FillingTimePropagate(v, s, nil))
}

// FillingTimePropagate is the low-level form with correlated inputs and the full gradient.
func FillingTimePropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(3, fillingCore, values, stdDevs, correlation, pos3Ranges, fillingNames)
}

// OpeningLoadU is OpeningLoad with one Measured for each input.
func OpeningLoadU(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor Measured) (Uncertain, error) {
	v, s := measuredParts(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor)
	return uncertain(OpeningLoadPropagate(v, s, nil))
}

// OpeningLoadPropagate is the low-level form with correlated inputs and the full gradient.
func OpeningLoadPropagate(values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return propagateCore(4, openingLoadCore, values, stdDevs, correlation, loadRanges, loadNames)
}

// OpeningLoadGU is OpeningLoadGWith with one Measured for each input (s nil gives the defaults). The
// standard deviation of the setting standard_gravity is in the variance.
func OpeningLoadGU(s *Settings, dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass Measured) (Uncertain, error) {
	v, sd := measuredParts(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass)
	return uncertain(OpeningLoadGPropagate(s, v, sd, nil))
}

// OpeningLoadGPropagate is the low-level form with correlated inputs and the full gradient.
func OpeningLoadGPropagate(s *Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if s == nil {
		d := DefaultSettings()
		s = &d
	}
	if err := shape(5, values, stdDevs, correlation); err != nil {
		return Propagated{}, err
	}
	g := s.StandardGravity
	if !positive.contains(g.Value) || !isFinite(g.StdDev) || g.StdDev < 0 {
		return Propagated{}, &Error{Kind: KindBadSetting, Argument: "standard_gravity"}
	}
	if err := check(values[4], positive, "mass"); err != nil {
		return Propagated{}, err
	}
	f, grad, _, err := openingLoadCore(values[:4])
	if err != nil {
		return Propagated{}, err
	}
	mass := values[4]
	a := f / mass
	gradient := []float64{grad[0] / mass / g.Value, grad[1] / mass / g.Value, grad[2] / mass / g.Value,
		grad[3] / mass / g.Value, -a / mass / g.Value}
	value := a / g.Value
	return propagate(value, gradient, values, stdDevs, correlation, loadGRanges, loadGNames, sq(value/g.Value*g.StdDev))
}
