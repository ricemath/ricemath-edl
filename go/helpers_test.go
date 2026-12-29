package edl

import (
	"math"
	"os"
	"testing"

	"github.com/ricemath/ricemath-edl/go/internal/fixture"
)

func root(t *testing.T) string {
	t.Helper()
	wd, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	r, err := fixture.Root(wd)
	if err != nil {
		t.Fatal(err)
	}
	return r
}

func rel(a, b float64) float64 {
	return math.Abs(a-b) / math.Max(math.Abs(b), math.SmallestNonzeroFloat64)
}
