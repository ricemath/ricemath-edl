package edl_test

import (
	"fmt"

	edl "github.com/ricemath/ricemath-edl/go"
)

// ExampleDescentRateU is the example of the section `Number types` of README.md.
func ExampleDescentRateU() {
	u, _ := edl.DescentRateU(edl.Measured{Value: 80, StdDev: 1}, edl.Measured{Value: 9.81, StdDev: 0.01},
		edl.Measured{Value: 1.2, StdDev: 0.02}, edl.Measured{Value: 20, StdDev: 0.5})
	fmt.Printf("%.3f +/- %.3f\n", u.Value, u.StdDev)
	p, _ := edl.DescentRatePropagate([]float64{80, 9.81, 1.2, 20}, []float64{1, 0.01, 0.02, 0.5}, nil)
	fmt.Printf("%.3f +/- %.3f, %d derivatives\n", p.Output.Value, p.Output.StdDev, len(p.Gradient))
	// Output:
	// 8.087 +/- 0.132
	// 8.087 +/- 0.132, 4 derivatives
}
