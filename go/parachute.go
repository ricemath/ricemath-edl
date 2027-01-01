package edl

import "math"

var (
	anyValue     = interval{lo: math.Inf(-1), hi: inf}
	unitHalfOpen = interval{lo: 0, hi: 1, hiClosed: true}
)

type argCheck struct {
	v    float64
	r    interval
	name string
}

func checkAll(list ...argCheck) error {
	for _, a := range list {
		if err := check(a.v, a.r, a.name); err != nil {
			return err
		}
	}
	return nil
}

// DescentRate gives the steady descent rate in m/s: mass in kg, gravity in m/s^2, air density in kg/m^3
// and drag area (drag coefficient times area) in m^2.
func DescentRate(mass, gravity, density, dragArea float64) (float64, error) {
	if err := checkAll(argCheck{mass, positive, "mass"}, argCheck{gravity, positive, "gravity"},
		argCheck{density, positive, "density"}, argCheck{dragArea, positive, "drag_area"}); err != nil {
		return 0, err
	}
	return finite(math.Sqrt(2*mass*gravity/(density*dragArea)), "mass")
}

// DragAreaForRate gives the drag area in m^2 for a wanted steady descent rate in m/s.
func DragAreaForRate(mass, gravity, density, rate float64) (float64, error) {
	if err := checkAll(argCheck{mass, positive, "mass"}, argCheck{gravity, positive, "gravity"},
		argCheck{density, positive, "density"}, argCheck{rate, positive, "rate"}); err != nil {
		return 0, err
	}
	return finite(2*mass*gravity/(density*rate*rate), "mass")
}

// CanopyDiameter gives the diameter in m of a circular canopy for a drag area in m^2 and a drag coefficient.
func CanopyDiameter(dragArea, dragCoefficient float64) (float64, error) {
	if err := checkAll(argCheck{dragArea, positive, "drag_area"},
		argCheck{dragCoefficient, positive, "drag_coefficient"}); err != nil {
		return 0, err
	}
	return finite(math.Sqrt(4*dragArea/(math.Pi*dragCoefficient)), "drag_area")
}

// FillingTime gives the time in s to fill a canopy: fill constant, nominal diameter in m, speed in m/s.
func FillingTime(fillConstant, nominalDiameter, speed float64) (float64, error) {
	if err := checkAll(argCheck{fillConstant, positive, "fill_constant"},
		argCheck{nominalDiameter, positive, "nominal_diameter"}, argCheck{speed, positive, "speed"}); err != nil {
		return 0, err
	}
	return finite(fillConstant*nominalDiameter/speed, "fill_constant")
}

// OpeningLoad gives the opening load in N: dynamic pressure in Pa, drag area in m^2, opening load factor
// and load reduction factor (above 0 and at most 1).
func OpeningLoad(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor float64) (float64, error) {
	if err := checkAll(argCheck{dynamicPressure, positive, "dynamic_pressure"},
		argCheck{dragArea, positive, "drag_area"}, argCheck{openingLoadFactor, positive, "opening_load_factor"},
		argCheck{loadReductionFactor, unitHalfOpen, "load_reduction_factor"}); err != nil {
		return 0, err
	}
	return finite(dynamicPressure*dragArea*openingLoadFactor*loadReductionFactor, "dynamic_pressure")
}

// OpeningLoadG gives the opening load as a deceleration in g, with the default settings.
func OpeningLoadG(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass float64) (float64, error) {
	return OpeningLoadGWith(nil, dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass)
}

// OpeningLoadGWith is OpeningLoadG with the settings of the caller (nil gives the defaults). It uses
// the setting standard_gravity.
func OpeningLoadGWith(s *Settings, dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor, mass float64) (float64, error) {
	if s == nil {
		d := DefaultSettings()
		s = &d
	}
	g := s.StandardGravity
	if !positive.contains(g.Value) || !isFinite(g.StdDev) || g.StdDev < 0 {
		return 0, &Error{Kind: KindBadSetting, Argument: "standard_gravity"}
	}
	if err := check(mass, positive, "mass"); err != nil {
		return 0, err
	}
	f, err := OpeningLoad(dynamicPressure, dragArea, openingLoadFactor, loadReductionFactor)
	if err != nil {
		return 0, err
	}
	return f / mass / g.Value, nil
}

// DeploymentLimits are the tested limits of Mach number and dynamic pressure (Pa) of a parachute.
type DeploymentLimits struct {
	MachMin, MachMax                       float64
	DynamicPressureMin, DynamicPressureMax float64
}

// LimitCheck tells for each limit whether the flight state is inside it.
type LimitCheck struct {
	MachMin, MachMax                       bool
	DynamicPressureMin, DynamicPressureMax bool
}

// All is true when every limit is kept.
func (c LimitCheck) All() bool {
	return c.MachMin && c.MachMax && c.DynamicPressureMin && c.DynamicPressureMax
}

// WithinDeploymentLimits compares a Mach number and a dynamic pressure in Pa with the limits.
func WithinDeploymentLimits(mach, dynamicPressure float64, limits DeploymentLimits) (LimitCheck, error) {
	if err := checkAll(argCheck{mach, nonNegative, "mach"}, argCheck{dynamicPressure, nonNegative, "dynamic_pressure"},
		argCheck{limits.MachMin, nonNegative, "limits"}, argCheck{limits.MachMax, nonNegative, "limits"},
		argCheck{limits.DynamicPressureMin, nonNegative, "limits"},
		argCheck{limits.DynamicPressureMax, nonNegative, "limits"}); err != nil {
		return LimitCheck{}, err
	}
	if limits.MachMin > limits.MachMax || limits.DynamicPressureMin > limits.DynamicPressureMax {
		return LimitCheck{}, &Error{Kind: KindOutOfRange, Argument: "limits"}
	}
	return LimitCheck{
		MachMin: mach >= limits.MachMin, MachMax: mach <= limits.MachMax,
		DynamicPressureMin: dynamicPressure >= limits.DynamicPressureMin,
		DynamicPressureMax: dynamicPressure <= limits.DynamicPressureMax,
	}, nil
}

// WindDriftResult is the drift in m (east, north) and the time of descent in s.
type WindDriftResult struct{ East, North, Time float64 }

// WindDrift adds the drift of each layer, from the top: layer heights in m, descent rates in m/s and
// wind in m/s (east and north). The four slices have the same length, at least 1.
func WindDrift(layerHeights, descentRates, windEast, windNorth []float64) (WindDriftResult, error) {
	n := len(layerHeights)
	if n == 0 || len(descentRates) != n || len(windEast) != n || len(windNorth) != n {
		return WindDriftResult{}, &Error{Kind: KindOutOfRange, Argument: "layers"}
	}
	for i := 0; i < n; i++ {
		if err := checkAll(argCheck{layerHeights[i], positive, "layer_heights"},
			argCheck{descentRates[i], positive, "descent_rates"},
			argCheck{windEast[i], anyValue, "wind_east"}, argCheck{windNorth[i], anyValue, "wind_north"}); err != nil {
			return WindDriftResult{}, err
		}
	}
	var e, nn, t float64
	for i := 0; i < n; i++ {
		dt := layerHeights[i] / descentRates[i]
		e += windEast[i] * dt
		nn += windNorth[i] * dt
		t += dt
	}
	var r WindDriftResult
	var err error
	if r.East, err = finite(e, "wind_east"); err != nil {
		return WindDriftResult{}, err
	}
	if r.North, err = finite(nn, "wind_north"); err != nil {
		return WindDriftResult{}, err
	}
	if r.Time, err = finite(t, "layer_heights"); err != nil {
		return WindDriftResult{}, err
	}
	return r, nil
}

// Ellipse is the error ellipse of a landing: axes in m, the angle of the major axis in rad, and the
// share of landings inside it.
type Ellipse struct{ Major, Minor, Angle, ShareInside float64 }

const symmetryTolerance = 1e-9

// LandingEllipse gives the ellipse of k standard deviations for a 2 by 2 covariance matrix in m^2.
func LandingEllipse(covariance [2][2]float64, k float64) (Ellipse, error) {
	if err := check(k, positive, "k"); err != nil {
		return Ellipse{}, err
	}
	a, b, c, d := covariance[0][0], covariance[0][1], covariance[1][0], covariance[1][1]
	for _, x := range []float64{a, b, c, d} {
		if err := check(x, anyValue, "covariance"); err != nil {
			return Ellipse{}, err
		}
	}
	scale := math.Max(math.Max(math.Abs(a), math.Abs(d)), math.Abs(b))
	if math.Abs(b-c) > symmetryTolerance*scale || a < 0 || d < 0 || a*d-b*c < -symmetryTolerance*scale*scale {
		return Ellipse{}, &Error{Kind: KindOutOfRange, Argument: "covariance"}
	}
	mid := (a + d) / 2
	rad := math.Hypot((a-d)/2, b)
	share, err := finite(1-math.Exp(-k*k/2), "k")
	if err != nil {
		return Ellipse{}, err
	}
	return Ellipse{
		Major: k * math.Sqrt(mid+rad), Minor: k * math.Sqrt(math.Max(mid-rad, 0)),
		Angle: math.Atan2(2*b, a-d) / 2, ShareInside: share,
	}, nil
}

// DescentRateBatch writes one DescentRate result per element into out.
// Inputs must have the length of out; invalid elements become NaN and the first error is returned.
// Use disjoint slices or identical input and output slices; shifted overlaps are not supported.
func DescentRateBatch(mass, gravity, density, dragArea []float64, out []float64) error {
	return runBatch(out, []batchInput{{"mass", mass}, {"gravity", gravity}, {"density", density}, {"drag_area", dragArea}}, func(i int) (float64, error) {
		return DescentRate(mass[i], gravity[i], density[i], dragArea[i])
	})
}

// DragAreaForRateBatch writes one DragAreaForRate result per element into out.
// Inputs must have the length of out; invalid elements become NaN and the first error is returned.
// Use disjoint slices or identical input and output slices; shifted overlaps are not supported.
func DragAreaForRateBatch(mass, gravity, density, rate []float64, out []float64) error {
	return runBatch(out, []batchInput{{"mass", mass}, {"gravity", gravity}, {"density", density}, {"rate", rate}}, func(i int) (float64, error) {
		return DragAreaForRate(mass[i], gravity[i], density[i], rate[i])
	})
}

// CanopyDiameterBatch writes one CanopyDiameter result per element into out.
// Inputs must have the length of out; invalid elements become NaN and the first error is returned.
// Use disjoint slices or identical input and output slices; shifted overlaps are not supported.
func CanopyDiameterBatch(dragArea, dragCoefficient []float64, out []float64) error {
	return runBatch(out, []batchInput{{"drag_area", dragArea}, {"drag_coefficient", dragCoefficient}}, func(i int) (float64, error) {
		return CanopyDiameter(dragArea[i], dragCoefficient[i])
	})
}

// FillingTimeBatch writes one FillingTime result per element into out.
// Inputs must have the length of out; invalid elements become NaN and the first error is returned.
// Use disjoint slices or identical input and output slices; shifted overlaps are not supported.
func FillingTimeBatch(fillConstant, nominalDiameter, speed []float64, out []float64) error {
	return runBatch(out, []batchInput{{"fill_constant", fillConstant}, {"nominal_diameter", nominalDiameter}, {"speed", speed}}, func(i int) (float64, error) {
		return FillingTime(fillConstant[i], nominalDiameter[i], speed[i])
	})
}
