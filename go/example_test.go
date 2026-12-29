package edl_test

import (
	"errors"
	"fmt"

	edl "github.com/ricemath/ricemath-edl/go"
)

func Example() {
	f, err := edl.PlasmaFrequency(1e18)
	fmt.Printf("%.4e Hz %v\n", f, err)

	blocked, _ := edl.IsBlackedOut(1e18, 1.57542e9)
	fmt.Println("blacked out:", blocked)

	_, err = edl.PlasmaFrequency(-1)
	var e *edl.Error
	fmt.Println(errors.Is(err, edl.ErrOutOfRange), errors.As(err, &e), e.Argument)
	fmt.Println(err)

	s := edl.DefaultSettings()
	_ = s.Set("vacuum_permittivity", edl.Measured{Value: 8.85e-12, StdDev: 1e-14})
	f2, _ := edl.PlasmaFrequencyWith(&s, 1e18)
	fmt.Printf("%.4e Hz\n", f2)
	// Output:
	// 8.9787e+09 Hz <nil>
	// blacked out: true
	// true true electron_density
	// argument `electron_density` is outside its range
	// 8.9808e+09 Hz
}
