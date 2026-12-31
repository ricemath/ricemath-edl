package edl

import (
	"fmt"
	"math"
)

// BatchLengthError reports an input whose length differs from the output.
// No output is written on a length error.
type BatchLengthError struct {
	Argument        string
	Expected, Found int
}

func (e *BatchLengthError) Error() string {
	return fmt.Sprintf("slice `%s` has length %d, the result slice has length %d", e.Argument, e.Found, e.Expected)
}

// BatchElementError reports the first invalid element and wraps its scalar error.
// All elements are evaluated; each invalid element is written as NaN.
type BatchElementError struct {
	Index int
	Err   error
}

func (e *BatchElementError) Error() string {
	return fmt.Sprintf("element %d: %v", e.Index, e.Err)
}

// Unwrap exposes the scalar error to errors.Is and errors.As.
func (e *BatchElementError) Unwrap() error { return e.Err }

type batchInput struct {
	name   string
	values []float64
}

func runBatch(out []float64, inputs []batchInput, scalar func(int) (float64, error)) error {
	for _, input := range inputs {
		if len(input.values) != len(out) {
			return &BatchLengthError{Argument: input.name, Expected: len(out), Found: len(input.values)}
		}
	}
	var first error
	for i := range out {
		value, err := scalar(i)
		if err != nil {
			value = math.NaN()
			if first == nil {
				first = &BatchElementError{Index: i, Err: err}
			}
		}
		out[i] = value
	}
	return first
}
