package edl

import (
	"errors"
	"testing"

	"github.com/ricemath/ricemath-edl/go/internal/fixture"
)

func TestParachuteReplay(t *testing.T) {
	rows, err := fixture.Rows(root(t), "parachute")
	if err != nil || len(rows) == 0 {
		t.Fatalf("no parachute rows: %v", err)
	}
	n := 0
	for _, r := range rows {
		x := r.Inputs
		var got float64
		var err error
		switch r.Name {
		case "descent_rate":
			got, err = DescentRate(x[0], x[1], x[2], x[3])
		case "drag_area_for_rate":
			got, err = DragAreaForRate(x[0], x[1], x[2], x[3])
		case "canopy_diameter":
			got, err = CanopyDiameter(x[0], x[1])
		case "filling_time":
			got, err = FillingTime(x[0], x[1], x[2])
		case "opening_load":
			got, err = OpeningLoad(x[0], x[1], x[2], x[3])
		case "opening_load_g":
			got, err = OpeningLoadG(x[0], x[1], x[2], x[3], x[4])
		case "check_rate_example":
			got, err = DescentRate(100, 9.80665, 1.225, 40)
		case "check_share_k1", "check_share_k3":
			k := 1.0
			if r.Name == "check_share_k3" {
				k = 3
			}
			var e Ellipse
			e, err = LandingEllipse([2][2]float64{{1, 0}, {0, 1}}, k)
			got = e.ShareInside
		case "drift_cov":
			continue
		default:
			t.Fatalf("unknown row %s", r.Name)
		}
		if err != nil || rel(got, r.Value) > 1e-12 {
			t.Fatalf("%s %v: got %v (%v), want %v", r.Name, x, got, err, r.Value)
		}
		n++
	}
	if n < 12 {
		t.Fatalf("only %d rows replayed", n)
	}
}

func TestParachuteInvalidInputs(t *testing.T) {
	_, e1 := DescentRate(0, 9.8, 1, 1)
	_, e2 := DragAreaForRate(1, 9.8, 1, -1)
	_, e3 := CanopyDiameter(1, 0)
	_, e4 := FillingTime(1, 1, 0)
	_, e5 := OpeningLoad(1, 1, 1, 1.5)
	_, e6 := OpeningLoadG(1, 1, 1, 1, 0)
	_, e7 := WithinDeploymentLimits(-1, 1, DeploymentLimits{})
	_, e8 := WithinDeploymentLimits(1, 1, DeploymentLimits{MachMin: 2, MachMax: 1})
	_, e9 := WindDrift([]float64{1}, []float64{1, 2}, []float64{1}, []float64{1})
	_, e10 := WindDrift(nil, nil, nil, nil)
	_, e11 := LandingEllipse([2][2]float64{{1, 0.5}, {0, 1}}, 1)
	_, e12 := LandingEllipse([2][2]float64{{1, 0}, {0, 1}}, 0)
	for i, err := range []error{e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12} {
		var pe *Error
		if !errors.Is(err, ErrOutOfRange) || !errors.As(err, &pe) || pe.Argument == "" {
			t.Fatalf("case %d: %v", i+1, err)
		}
	}
	s := DefaultSettings()
	s.StandardGravity.Value = 0
	if _, err := OpeningLoadGWith(&s, 1, 1, 1, 1, 1); !errors.Is(err, ErrBadSetting) {
		t.Fatal(err)
	}
}

func TestParachuteStructuredCalls(t *testing.T) {
	c, err := WithinDeploymentLimits(1.5, 500, DeploymentLimits{MachMin: 1, MachMax: 2, DynamicPressureMin: 100, DynamicPressureMax: 400})
	if err != nil || !c.MachMin || !c.MachMax || !c.DynamicPressureMin || c.DynamicPressureMax || c.All() {
		t.Fatal(c, err)
	}
	one, err1 := WindDrift([]float64{3000}, []float64{5}, []float64{4}, []float64{-2})
	three, err3 := WindDrift([]float64{1000, 1000, 1000}, []float64{5, 5, 5}, []float64{4, 4, 4}, []float64{-2, -2, -2})
	if err1 != nil || err3 != nil || rel(one.East, three.East) > 1e-12 || rel(one.Time, three.Time) > 1e-12 {
		t.Fatal(one, three, err1, err3)
	}
	e, err := LandingEllipse([2][2]float64{{4, 0}, {0, 1}}, 2)
	if err != nil || rel(e.Major, 4) > 1e-12 || rel(e.Minor, 2) > 1e-12 || e.Angle != 0 {
		t.Fatal(e, err)
	}
}
