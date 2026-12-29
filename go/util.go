package edl

import (
	"math"
	"os"
)

var inf = math.Inf(1)

func isFinite(v float64) bool { return !math.IsNaN(v) && !math.IsInf(v, 0) }

func absf(v float64) float64   { return math.Abs(v) }
func roundf(v float64) float64 { return math.Round(v) }

func readFile(path string) (string, error) {
	b, err := os.ReadFile(path)
	return string(b), err
}
