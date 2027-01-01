package edl

import (
	"fmt"
	"math"
)

// WarningKind is the kind of a Warning.
type WarningKind int

// The kinds of warning of a result with an uncertainty.
const (
	// WarnNearLimit: the nominal value plus or minus 2 standard deviations leaves the range of the input.
	WarnNearLimit WarningKind = iota + 1
	// WarnOutsideCalibration: an input is outside the range where the calibration set was fitted.
	WarnOutsideCalibration
)

// Warning names the input that caused it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String gives the text of the warning, for example "near_limit: mass".
func (w Warning) String() string {
	kind := "near_limit"
	if w.Kind == WarnOutsideCalibration {
		kind = "outside_calibration"
	}
	return kind + ": " + w.Input
}

// Uncertain is a result with its standard deviation and an optional warning.
type Uncertain struct {
	Value, StdDev float64
	Warning       *Warning
}

// String gives "value +/- std_dev" and the warning when there is one.
func (u Uncertain) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is the result of a Propagate call: the output and the partial derivative for each input.
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

// UncertainKind says what is wrong with the uncertainty part of a call.
type UncertainKind int

// The kinds of error that only the forms with uncertainty have. The plain errors of a
// function (*Error) are returned as they are.
const (
	// KindBadStdDev: a standard deviation is negative, infinite or NaN.
	KindBadStdDev UncertainKind = iota + 1
	// KindBadCorrelation: the correlation matrix is refused.
	KindBadCorrelation
	// KindUnavailable: the result is not available at this point.
	KindUnavailable
)

// UncertainError is the error of the forms with uncertainty (not the plain errors of the function).
type UncertainError struct {
	Kind UncertainKind
	// Input names the input of a bad standard deviation.
	Input string
	// Reason says what is wrong with a correlation matrix or why a result is not available.
	Reason string
}

// ErrBadStdDev matches each UncertainError of kind KindBadStdDev with errors.Is.
var ErrBadStdDev = &UncertainError{Kind: KindBadStdDev}

// ErrBadCorrelation matches each UncertainError of kind KindBadCorrelation with errors.Is.
var ErrBadCorrelation = &UncertainError{Kind: KindBadCorrelation}

// ErrUnavailable matches each UncertainError of kind KindUnavailable with errors.Is.
var ErrUnavailable = &UncertainError{Kind: KindUnavailable}

// Error gives the plain text of the error.
func (e *UncertainError) Error() string {
	switch e.Kind {
	case KindBadStdDev:
		if e.Input == "" {
			return "std_dev is negative, infinite or NaN"
		}
		return fmt.Sprintf("std_dev of input `%s` is negative, infinite or NaN", e.Input)
	case KindBadCorrelation:
		return "correlation matrix " + e.Reason
	case KindUnavailable:
		return "unavailable: " + e.Reason
	}
	return "unknown error"
}

// Is makes errors.Is(err, ErrBadStdDev) true for each error of that kind.
func (e *UncertainError) Is(target error) bool {
	t, ok := target.(*UncertainError)
	return ok && t.Kind == e.Kind
}

func open(lo, hi float64) interval { return interval{lo: lo, hi: hi} }

// nearLimit is true when v plus or minus two standard deviations leaves the interval.
func (r interval) nearLimit(v, sd float64) bool {
	return !(r.contains(v-2*sd) && r.contains(v+2*sd))
}

const (
	pivotTolerance    = 1e-12
	couplingTolerance = 1e-9
)

func badCorrelation(reason string) error {
	return &UncertainError{Kind: KindBadCorrelation, Reason: reason}
}

func correlationOK(r [][]float64) error {
	n := len(r)
	for i := 0; i < n; i++ {
		if len(r[i]) != n {
			return badCorrelation("has the wrong size")
		}
	}
	for i := 0; i < n; i++ {
		if r[i][i] != 1 {
			return badCorrelation("has a diagonal other than 1")
		}
		for j := 0; j < i; j++ {
			if !isFinite(r[i][j]) || r[i][j] != r[j][i] {
				return badCorrelation("is not symmetric")
			}
		}
	}
	// Positive semidefinite: LDL^T with a tolerance for the pivots.
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	d := make([]float64, n)
	for j := 0; j < n; j++ {
		dj := r[j][j]
		for k := 0; k < j; k++ {
			dj -= l[j][k] * l[j][k] * d[k]
		}
		if dj < -pivotTolerance {
			return badCorrelation("is not positive semidefinite")
		}
		if dj >= pivotTolerance {
			d[j] = dj
		}
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k] * d[k]
			}
			if d[j] == 0 {
				if math.Abs(s) > couplingTolerance {
					return badCorrelation("is not positive semidefinite")
				}
				l[i][j] = 0
			} else {
				l[i][j] = s / d[j]
			}
		}
	}
	return nil
}

// shape checks that the slices of a Propagate call have the length n of the function.
func shape(n int, values, stdDevs []float64, correlation [][]float64) error {
	if len(values) != n {
		return &Error{Kind: KindOutOfRange, Argument: "values"}
	}
	if len(stdDevs) != n {
		return &Error{Kind: KindOutOfRange, Argument: "std_devs"}
	}
	if correlation != nil && len(correlation) != n {
		return badCorrelation("has the wrong size")
	}
	return nil
}

// propagate is the first-order propagation of spec/uncertainty.md: the variance is the sum of
// gradient[i] gradient[j] sd[i] sd[j] r[i][j] and extraVar (the part of the coefficients of a set).
// All modules use it.
func propagate(value float64, gradient, values, stdDevs []float64, correlation [][]float64,
	ranges []interval, names []string, extraVar float64) (Propagated, error) {
	n := len(gradient)
	for i := 0; i < n; i++ {
		if !isFinite(stdDevs[i]) || stdDevs[i] < 0 {
			return Propagated{}, &UncertainError{Kind: KindBadStdDev, Input: names[i]}
		}
	}
	if correlation != nil {
		if err := correlationOK(correlation); err != nil {
			return Propagated{}, err
		}
	}
	variance := extraVar
	for i := 0; i < n; i++ {
		if stdDevs[i] == 0 {
			continue
		}
		if !isFinite(gradient[i]) {
			return Propagated{}, &UncertainError{Kind: KindUnavailable, Reason: "the derivative is not finite at this point"}
		}
		for j := 0; j < n; j++ {
			if stdDevs[j] == 0 {
				continue
			}
			r := 0.0
			switch {
			case correlation != nil:
				r = correlation[i][j]
			case i == j:
				r = 1
			}
			if r == 0 {
				continue
			}
			variance += gradient[i] * gradient[j] * stdDevs[i] * stdDevs[j] * r
		}
	}
	stdDev := 0.0
	if isFinite(variance) {
		stdDev = math.Sqrt(math.Max(variance, 0))
	} else {
		scale := 0.0
		for i := 0; i < n; i++ {
			contribution := gradient[i] * stdDevs[i]
			if !isFinite(contribution) {
				return Propagated{}, &UncertainError{Kind: KindUnavailable, Reason: "the uncertainty is not finite"}
			}
			scale = math.Max(scale, math.Abs(contribution))
		}
		if scale == 0 {
			return Propagated{}, &UncertainError{Kind: KindUnavailable, Reason: "the uncertainty is not finite"}
		}
		scaledVariance := extraVar / scale / scale
		for i := 0; i < n; i++ {
			for j := 0; j < n; j++ {
				r := 0.0
				switch {
				case correlation != nil:
					r = correlation[i][j]
				case i == j:
					r = 1
				}
				if stdDevs[i] == 0 || stdDevs[j] == 0 || r == 0 {
					continue
				}
				scaledVariance += (gradient[i] * stdDevs[i] / scale) * (gradient[j] * stdDevs[j] / scale) * r
			}
		}
		if !isFinite(scaledVariance) {
			return Propagated{}, &UncertainError{Kind: KindUnavailable, Reason: "the uncertainty is not finite"}
		}
		stdDev = scale * math.Sqrt(math.Max(scaledVariance, 0))
	}
	out := Uncertain{Value: value, StdDev: stdDev}
	for i := 0; i < n; i++ {
		if stdDevs[i] > 0 && ranges[i].nearLimit(values[i], stdDevs[i]) {
			out.Warning = &Warning{Kind: WarnNearLimit, Input: names[i]}
			break
		}
	}
	return Propagated{Output: out, Gradient: append([]float64(nil), gradient...)}, nil
}

func measuredParts(m ...Measured) (values, stdDevs []float64) {
	for _, x := range m {
		values = append(values, x.Value)
		stdDevs = append(stdDevs, x.StdDev)
	}
	return
}
