// Package edl is a pure Go port of the ricemath-edl library: formulas for the
// entry, descent and landing of a probe, with settings that hold the cited
// constants.
package edl

import "fmt"

// Kind says what is wrong with a call.
type Kind int

// The kinds of error of a function.
const (
	// KindOutOfRange: an argument is outside the range where the formula holds.
	KindOutOfRange Kind = iota + 1
	// KindNotFinite: the result is not a finite number.
	KindNotFinite
	// KindBadSetting: a value in the settings is not finite or is outside its range.
	KindBadSetting
)

// Error is the error of a function. It names the argument or the setting.
type Error struct {
	Kind     Kind
	Argument string
}

// ErrOutOfRange matches each Error of kind KindOutOfRange with errors.Is.
var ErrOutOfRange = &Error{Kind: KindOutOfRange}

// ErrNotFinite matches each Error of kind KindNotFinite with errors.Is.
var ErrNotFinite = &Error{Kind: KindNotFinite}

// ErrBadSetting matches each Error of kind KindBadSetting with errors.Is.
var ErrBadSetting = &Error{Kind: KindBadSetting}

// Error gives the plain text of the error.
func (e *Error) Error() string {
	switch e.Kind {
	case KindOutOfRange:
		return fmt.Sprintf("argument `%s` is outside its range", e.Argument)
	case KindNotFinite:
		return fmt.Sprintf("the result is not finite for argument `%s`", e.Argument)
	case KindBadSetting:
		return fmt.Sprintf("setting `%s` is not valid", e.Argument)
	}
	return "unknown error"
}

// Is makes errors.Is(err, ErrOutOfRange) true for each error of that kind.
func (e *Error) Is(target error) bool {
	t, ok := target.(*Error)
	return ok && t.Kind == e.Kind && (t.Argument == "" || t.Argument == e.Argument)
}

// Measured is a number with its standard deviation.
type Measured struct {
	Value  float64
	StdDev float64
}

// Exact makes a number with a standard deviation of 0.
func Exact(v float64) Measured { return Measured{Value: v} }

type interval struct {
	lo, hi             float64
	loClosed, hiClosed bool
}

var (
	positive    = interval{lo: 0, hi: inf}
	nonNegative = interval{lo: 0, hi: inf, loClosed: true}
)

func (r interval) contains(v float64) bool {
	return isFinite(v) && (v > r.lo || (r.loClosed && v == r.lo)) && (v < r.hi || (r.hiClosed && v == r.hi))
}

func check(v float64, r interval, argument string) error {
	if r.contains(v) {
		return nil
	}
	return &Error{Kind: KindOutOfRange, Argument: argument}
}

func finite(v float64, argument string) (float64, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, &Error{Kind: KindNotFinite, Argument: argument}
}
