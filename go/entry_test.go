package edl

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-edl/go/internal/fixture"
)

func TestEntryReplay(t *testing.T) {
	rows, err := fixture.Rows(root(t), "entry_dynamics")
	if err != nil || len(rows) == 0 {
		t.Fatalf("no entry_dynamics rows: %v", err)
	}
	n := 0
	for _, r := range rows {
		if strings.HasPrefix(r.Name, "check_") {
			continue
		}
		x := r.Inputs
		var plainValue float64
		var p Propagated
		var err, perr error
		switch r.Name {
		case "ballistic_coefficient":
			plainValue, err = BallisticCoefficient(x[0], x[1], x[2])
			p, perr = BallisticCoefficientPropagate(x[:3], ones(3), nil)
		case "ballistic_entry_speed":
			plainValue, err = BallisticEntrySpeed(x[0], x[1], x[2], x[3], x[4])
			p, perr = BallisticEntrySpeedPropagate(x[:5], ones(5), nil)
		case "ballistic_peak_deceleration":
			plainValue, err = BallisticPeakDeceleration(x[0], x[1], x[2])
			p, perr = BallisticPeakDecelerationPropagate(x[:3], ones(3), nil)
		case "ballistic_peak_density":
			plainValue, err = BallisticPeakDensity(x[0], x[1], x[2])
			p, perr = BallisticPeakDensityPropagate(x[:3], ones(3), nil)
		case "ballistic_peak_speed":
			plainValue, err = BallisticPeakSpeed(x[0])
			p, perr = BallisticPeakSpeedPropagate(x[:1], ones(1), nil)
		case "glide_speed":
			plainValue, err = GlideSpeed(x[0], x[1], x[2], x[3], x[4], x[5])
			p, perr = GlideSpeedPropagate(x[:6], ones(6), nil)
		case "glide_range":
			plainValue, err = GlideRange(x[0], x[1], x[2], x[3])
			p, perr = GlideRangePropagate(x[:4], ones(4), nil)
		default:
			t.Fatalf("unknown row %s", r.Name)
		}
		if err != nil || perr != nil {
			t.Fatalf("%s %v: %v %v", r.Name, x, err, perr)
		}
		if rel(plainValue, r.Value) > replayTolerance {
			t.Fatalf("%s %v: got %v, want %v", r.Name, x, plainValue, r.Value)
		}
		if p.Output.Value != plainValue {
			t.Fatalf("%s: propagate value %v differs from plain %v", r.Name, p.Output.Value, plainValue)
		}
		sameGradient(t, r.Name, p.Gradient, r.Gradient)
		n++
	}
	if n != 16 {
		t.Fatalf("%d rows replayed, want 16", n)
	}
}

func TestEntryCheckRows(t *testing.T) {
	rows, err := fixture.Rows(root(t), "entry_dynamics")
	if err != nil {
		t.Fatal(err)
	}
	want := map[string]float64{}
	for _, r := range rows {
		want[r.Name] = r.Value
	}
	a, err := BallisticPeakDecelerationG(11000, -6.5*math.Pi/180, 7200)
	if err != nil || rel(a, want["check_peak_g_11000_6.5deg_7200"]) > replayTolerance {
		t.Fatal(a, err)
	}
	v, err := BallisticPeakSpeed(1)
	if err != nil || rel(v, want["check_speed_ratio_at_peak"]) > replayTolerance {
		t.Fatal(v, err)
	}
	if _, err := BallisticPeakDecelerationGWith(nil, 11000, -6.5*math.Pi/180, 7200); err != nil {
		t.Fatal(err)
	}
}

func wantOutOfRange(t *testing.T, name, arg string, err error) {
	t.Helper()
	var pe *Error
	if !errors.Is(err, ErrOutOfRange) || !errors.As(err, &pe) || pe.Argument != arg {
		t.Fatalf("%s: want out of range for %s, got %v", name, arg, err)
	}
}

func TestEntryInvalidInputs(t *testing.T) {
	_, e := BallisticCoefficient(0, 1, 1)
	wantOutOfRange(t, "BallisticCoefficient", "mass", e)
	_, e = BallisticEntrySpeed(11000, 0, 1, 7200, 300)
	wantOutOfRange(t, "BallisticEntrySpeed", "entry_angle", e)
	_, e = BallisticPeakDeceleration(11000, -0.1, 0)
	wantOutOfRange(t, "BallisticPeakDeceleration", "scale_height", e)
	_, e = BallisticPeakDecelerationG(-1, -0.1, 7200)
	wantOutOfRange(t, "BallisticPeakDecelerationG", "entry_speed", e)
	_, e = BallisticPeakDensity(300, 0.1, 7200)
	wantOutOfRange(t, "BallisticPeakDensity", "entry_angle", e)
	_, e = BallisticPeakSpeed(0)
	wantOutOfRange(t, "BallisticPeakSpeed", "entry_speed", e)
	_, e = BallisticPeakWithSurface(7000, -0.2, -1, 8000, 1e5)
	wantOutOfRange(t, "BallisticPeakWithSurface", "surface_density", e)
	_, e = GlideSpeed(6.4e6, 9.5, 1, 300, 1, math.Pi)
	wantOutOfRange(t, "GlideSpeed", "bank", e)
	_, e = GlideRange(6.4e6, 9.5, 8000, 1)
	wantOutOfRange(t, "GlideRange", "speed", e)
	_, e = EntryRates([4]float64{0, 0, 7000, 0}, 0, 100, 0, 0, 3.986e14)
	wantOutOfRange(t, "EntryRates", "state", e)
	_, e = IntegrateEntry(earth(1.2, 0, 300), [4]float64{6.49e6, 0, 7800, -0.05}, 0.5, 0, 120e3, 1, nil)
	wantOutOfRange(t, "IntegrateEntry", "max_steps", e)
	_, e = EntryCorridor(earth(1.2, 0.3, 300), CorridorSearch{})
	wantOutOfRange(t, "EntryCorridor", "tolerance", e)
	s := DefaultSettings()
	s.StandardGravity.Value = 0
	if _, e = BallisticPeakDecelerationGWith(&s, 11000, -0.1, 7200); !errors.Is(e, ErrBadSetting) {
		t.Fatal(e)
	}
	_, e = BallisticPeakDecelerationGU(nil, Exact(-1), Exact(-0.1), Exact(7200))
	wantOutOfRange(t, "BallisticPeakDecelerationGU", "entry_speed", e)
	if _, e = BallisticCoefficientU(Exact(1), Exact(1), Measured{Value: 1, StdDev: -1}); !errors.Is(e, ErrBadStdDev) {
		t.Fatal(e)
	}
}

func TestEntryUncertainForms(t *testing.T) {
	r, err := BallisticPeakDecelerationGU(nil, Measured{Value: 11000, StdDev: 100}, Measured{Value: -0.1134, StdDev: 0.002}, Exact(7200))
	if err != nil || r.StdDev <= 0 {
		t.Fatal(r, err)
	}
	p, err := BallisticPeakDecelerationGPropagate(nil, []float64{11000, -0.1, 7200}, make([]float64, 3), nil)
	if err != nil || p.Output.StdDev != 0 {
		t.Fatal(p, err)
	}
	u, err := GlideSpeedU(Exact(6.471e6), Exact(9.5), Exact(1e-4), Exact(300), Exact(1.2), Exact(0.3))
	if err != nil || u.StdDev != 0 {
		t.Fatal(u, err)
	}
}

func TestBallisticPeakWithSurface(t *testing.T) {
	p, err := BallisticPeakWithSurface(11000, -6.5*math.Pi/180, 1.2, 7200, 300)
	if err != nil || !p.Reached || rel(p.Deceleration/9.80665, 35.68342044) > 1e-9 {
		t.Fatal(p, err)
	}
	q, err := BallisticPeakWithSurface(7000, -0.2, 1.2, 8000, 1e5)
	v, _ := BallisticEntrySpeed(7000, -0.2, 1.2, 8000, 1e5)
	if err != nil || q.Reached || q.Density != 1.2 || q.Speed != v {
		t.Fatal(q, err)
	}
}

func earth(rho0, ld, beta float64) EntryModel {
	return EntryModel{Mu: 3.986e14, PlanetRadius: 6.371e6, SurfaceDensity: rho0, ScaleHeight: 7200,
		BallisticCoefficient: beta, LD: ld}
}

func TestEntryRatesEquations(t *testing.T) {
	r, v, g := 6.5e6, 7500.0, -0.05
	d, err := EntryRates([4]float64{r, 0.3, v, g}, 1e-4, 300, 0.5, 0.2, 3.986e14)
	if err != nil {
		t.Fatal(err)
	}
	dv := -1e-4*v*v/600 - 3.986e14/(r*r)*math.Sin(g)
	dg := 1e-4*v*0.5*math.Cos(0.2)/600 - (3.986e14/(r*r*v)-v/r)*math.Cos(g)
	if rel(d[0], v*math.Sin(g)) > 1e-14 || rel(d[1], v*math.Cos(g)/r) > 1e-14 || rel(d[2], dv) > 1e-14 || rel(d[3], dg) > 1e-14 {
		t.Fatal(d)
	}
}

func TestIntegrateEntryAndCorridor(t *testing.T) {
	path := make([][5]float64, 8)
	out, err := IntegrateEntry(earth(1.2, 0, 300), [4]float64{6.371e6 + 120e3, 0, 7800, -0.05}, 0.5, 10000, 120e3, 1, path)
	if err != nil || out.Reason != EndGround || out.PeakDeceleration <= 0 || out.Stored != 8 || path[0][1] != 6.371e6+120e3 {
		t.Fatal(out, err)
	}
	search := CorridorSearch{EntrySpeed: 11000, TopHeight: 120e3, Step: 0.5, MaxSteps: 20000, DecelerationLimit: 25 * 9.80665,
		SteepBracket: [2]float64{-0.15, -0.5}, ShallowBracket: [2]float64{-0.01, -0.15}, Tolerance: 1e-4}
	model := earth(1.2, 0.3, 300)
	c, err := EntryCorridor(model, search)
	if err != nil || c.Shallowest <= c.Steepest {
		t.Fatal(c, err)
	}
	run := func(a float64) EntryOutcome {
		o, err := IntegrateEntry(model, [4]float64{6.371e6 + 120e3, 0, 11000, a}, 0.5, 20000, 120e3, 1, nil)
		if err != nil {
			t.Fatal(err)
		}
		return o
	}
	if run(c.Steepest).PeakDeceleration > search.DecelerationLimit || run(c.Steepest-2e-4).PeakDeceleration <= search.DecelerationLimit {
		t.Fatal("steep limit does not hold")
	}
	if run(c.Shallowest).Reason == EndLeftAtmosphere || run(c.Shallowest+2e-4).Reason != EndLeftAtmosphere {
		t.Fatal("shallow limit does not hold")
	}
	search.SteepBracket = [2]float64{-0.15, -0.16}
	_, err = EntryCorridor(model, search)
	wantOutOfRange(t, "EntryCorridor", "steep_bracket", err)
	search.SteepBracket = [2]float64{-0.15, -0.5}
	search.ShallowBracket = [2]float64{-0.15, -0.2}
	_, err = EntryCorridor(model, search)
	wantOutOfRange(t, "EntryCorridor", "shallow_bracket", err)
}
