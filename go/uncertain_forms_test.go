package edl

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-edl/go/internal/fixture"
)

// gradientTolerance is the tolerance of the gradient of the Rust replay (tests/plasma.rs, tests/parachute.rs).
const gradientTolerance = 1e-9

// unitSD gives the default settings with a standard deviation 1 on the number i only
// (eps_0, m_e, e, k, h, c), as the Rust replay does.
func unitSD(i int) *Settings {
	s := DefaultSettings()
	names := []string{"", "electron_mass", "elementary_charge", "boltzmann_constant", "planck_constant", "speed_of_light"}
	set := func(m *Measured, on bool) {
		m.StdDev = 0
		if on {
			m.StdDev = 1
		}
	}
	set(&s.VacuumPermittivity, i == 0)
	for j := 1; j < len(names); j++ {
		k := fieldIndex(names[j])
		m := s.Constants.v[k]
		set(&m, i == j)
		s.Constants.v[k] = m
	}
	return &s
}

// plasmaForms runs the plain call and the Propagate call of a row (the same cases as the Rust replay).
func plasmaForms(s *Settings, name string, x []float64) (float64, []float64, float64, error) {
	z := make([]float64, len(x))
	var plain float64
	var p Propagated
	var perr, err error
	switch name {
	case "ionization_fraction":
		plain, err = IonizationFractionWith(s, x[0], x[1], x[2], x[3])
		p, perr = IonizationFractionPropagate(s, x[:4], z, nil)
	case "electron_density":
		plain, err = ElectronDensityWith(s, x[0], x[1], x[2], x[3])
		p, perr = ElectronDensityPropagate(s, x[:4], z, nil)
	case "plasma_frequency":
		plain, err = PlasmaFrequencyWith(s, x[0])
		p, perr = PlasmaFrequencyPropagate(s, x[:1], z, nil)
	case "critical_electron_density":
		plain, err = CriticalElectronDensityWith(s, x[0])
		p, perr = CriticalElectronDensityPropagate(s, x[:1], z, nil)
	case "debye_length":
		plain, err = DebyeLengthWith(s, x[0], x[1])
		p, perr = DebyeLengthPropagate(s, x[:2], z, nil)
	case "plasma_refractive_index_re", "plasma_refractive_index_im":
		re, im, e := PlasmaRefractiveIndexWith(s, x[0], x[1], x[2])
		pp, e2 := PlasmaRefractiveIndexPropagate(s, x[:3], z, nil)
		err, perr = e, e2
		plain, p = re, pp[0]
		if strings.HasSuffix(name, "_im") {
			plain, p = im, pp[1]
		}
	case "plasma_attenuation_db_per_m":
		plain, err = PlasmaAttenuationDbPerMWith(s, x[0], x[1], x[2])
		p, perr = PlasmaAttenuationDbPerMPropagate(s, x[:3], z, nil)
	case "layer_attenuation_db":
		plain, err = LayerAttenuationDbWith(s, x[0], x[1], x[2], x[3])
		p, perr = LayerAttenuationDbPropagate(s, x[:4], z, nil)
	default:
		return 0, nil, 0, errors.New("unknown row " + name)
	}
	if err == nil {
		err = perr
	}
	if err == nil && p.Output.Value != plain {
		err = errors.New("propagate value differs from the plain value")
	}
	return plain, p.Gradient, p.Output.StdDev, err
}

func TestPlasmaUncertainReplay(t *testing.T) {
	rows, err := fixture.Rows(root(t), "plasma")
	if err != nil {
		t.Fatal(err)
	}
	nGrad, nSet := 0, 0
	for _, r := range rows {
		switch {
		case strings.HasPrefix(r.Name, "check_"):
		case strings.HasPrefix(r.Name, "setting_"):
			for i, want := range r.Gradient {
				v, _, sd, err := plasmaForms(unitSD(i), strings.TrimPrefix(r.Name, "setting_"), r.Inputs)
				if err != nil || rel(v, r.Value) > replayTolerance ||
					math.Abs(sd-math.Abs(want)) > gradientTolerance*math.Max(math.Abs(want), 1e-300) {
					t.Fatalf("%s %v setting %d: value %v sd %v (%v), want %v", r.Name, r.Inputs, i, v, sd, err, want)
				}
			}
			nSet++
		default:
			v, g, _, err := plasmaForms(nil, r.Name, r.Inputs)
			if err != nil || rel(v, r.Value) > replayTolerance {
				t.Fatalf("%s %v: %v (%v), want %v", r.Name, r.Inputs, v, err, r.Value)
			}
			if len(g) != len(r.Gradient) {
				t.Fatalf("%s: %d partials, want %d", r.Name, len(g), len(r.Gradient))
			}
			for i := range g {
				if rel(g[i], r.Gradient[i]) > gradientTolerance {
					t.Fatalf("%s %v d%d: %v vs %v", r.Name, r.Inputs, i, g[i], r.Gradient[i])
				}
			}
			nGrad++
		}
	}
	if nGrad < 25 || nSet < 12 {
		t.Fatalf("only %d gradient rows and %d setting rows replayed", nGrad, nSet)
	}
}

func TestParachuteUncertainReplay(t *testing.T) {
	rows, err := fixture.Rows(root(t), "parachute")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, r := range rows {
		x := r.Inputs
		z := make([]float64, len(x))
		var p Propagated
		switch r.Name {
		case "descent_rate":
			p, err = DescentRatePropagate(x, z, nil)
		case "drag_area_for_rate":
			p, err = DragAreaForRatePropagate(x, z, nil)
		case "canopy_diameter":
			p, err = CanopyDiameterPropagate(x, z, nil)
		case "filling_time":
			p, err = FillingTimePropagate(x, z, nil)
		case "opening_load":
			p, err = OpeningLoadPropagate(x, z, nil)
		case "opening_load_g":
			p, err = OpeningLoadGPropagate(nil, x, z, nil)
		default:
			continue
		}
		if err != nil || rel(p.Output.Value, r.Value) > replayTolerance || len(p.Gradient) != len(r.Gradient) {
			t.Fatalf("%s %v: %v (%v), want %v", r.Name, x, p.Output.Value, err, r.Value)
		}
		for i := range p.Gradient {
			if rel(p.Gradient[i], r.Gradient[i]) > gradientTolerance {
				t.Fatalf("%s d%d: %v vs %v", r.Name, i, p.Gradient[i], r.Gradient[i])
			}
		}
		n++
	}
	if n != 12 {
		t.Fatalf("%d rows replayed, want 12", n)
	}
}

// The fixtures have no row for the U forms, the standard gravity or the correlation: these tests compare
// with the plain function and a central difference (no fixture is typed here).
func TestUncertainFormsAgainstCentralDifference(t *testing.T) {
	type form struct {
		name  string
		x     []float64
		plain func(x []float64) float64
		prop  func(x, sd []float64, c [][]float64) (Propagated, error)
	}
	forms := []form{
		{"plasma_frequency", []float64{1e18}, func(x []float64) float64 { v, _ := PlasmaFrequency(x[0]); return v },
			func(x, sd []float64, c [][]float64) (Propagated, error) {
				return PlasmaFrequencyPropagate(nil, x, sd, c)
			}},
		{"debye_length", []float64{6000, 1e18}, func(x []float64) float64 { v, _ := DebyeLength(x[0], x[1]); return v },
			func(x, sd []float64, c [][]float64) (Propagated, error) { return DebyeLengthPropagate(nil, x, sd, c) }},
		{"layer_attenuation_db", []float64{1e18, 1e9, 1e9, 0.2}, func(x []float64) float64 { v, _ := LayerAttenuationDb(x[0], x[1], x[2], x[3]); return v },
			func(x, sd []float64, c [][]float64) (Propagated, error) {
				return LayerAttenuationDbPropagate(nil, x, sd, c)
			}},
		{"opening_load_g", []float64{2000, 40, 1.5, 0.5, 100}, func(x []float64) float64 { v, _ := OpeningLoadG(x[0], x[1], x[2], x[3], x[4]); return v },
			func(x, sd []float64, c [][]float64) (Propagated, error) { return OpeningLoadGPropagate(nil, x, sd, c) }},
	}
	for _, f := range forms {
		p, err := f.prop(f.x, make([]float64, len(f.x)), nil)
		if err != nil || p.Output.Value != f.plain(f.x) {
			t.Fatalf("%s: %v %v", f.name, p, err)
		}
		for i := range f.x {
			h := 1e-5 * math.Abs(f.x[i])
			up := append([]float64(nil), f.x...)
			dn := append([]float64(nil), f.x...)
			up[i] += h
			dn[i] -= h
			want := (f.plain(up) - f.plain(dn)) / (2 * h)
			if rel(p.Gradient[i], want) > 1e-6 {
				t.Fatalf("%s d%d: %v vs central difference %v", f.name, i, p.Gradient[i], want)
			}
		}
	}
}

func TestPlasmaAndParachuteUncertainForms(t *testing.T) {
	u, err := DescentRateU(Measured{Value: 100, StdDev: 1}, Exact(9.80665), Exact(1.225), Exact(40))
	if err != nil || rel(u.StdDev, 0.5*0.01*u.Value) > 1e-12 {
		t.Fatal(u, err)
	}
	if _, err := CanopyDiameterU(Measured{Value: 40, StdDev: -1}, Exact(0.8)); !errors.Is(err, ErrBadStdDev) {
		t.Fatal(err)
	}
	if _, err := FillingTimeU(Exact(-1), Exact(1), Exact(1)); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
	// The load reduction factor next to 1 gives a warning.
	u, err = OpeningLoadU(Exact(2000), Exact(40), Exact(1.5), Measured{Value: 0.9, StdDev: 0.06})
	if err != nil || u.Warning == nil || u.Warning.Input != "load_reduction_factor" {
		t.Fatal(u, err)
	}
	// The standard deviation of standard_gravity is in the variance of OpeningLoadG.
	s := DefaultSettings()
	s.StandardGravity = Measured{Value: 9.80665, StdDev: 0.0098}
	u, err = OpeningLoadGU(&s, Exact(2000), Exact(40), Exact(1.5), Exact(0.5), Exact(100))
	if err != nil || rel(u.StdDev, u.Value*0.0098/9.80665) > 1e-12 {
		t.Fatal(u, err)
	}
	s.StandardGravity = Measured{Value: -1}
	if _, err := OpeningLoadGU(&s, Exact(2000), Exact(40), Exact(1.5), Exact(0.5), Exact(100)); !errors.Is(err, ErrBadSetting) {
		t.Fatal(err)
	}
	// Plasma frequency: no derivative at density 0.
	if _, err := PlasmaFrequencyU(nil, Measured{Value: 0, StdDev: 1e10}); !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
	if u, err := PlasmaFrequencyU(nil, Exact(0)); err != nil || u.Value != 0 {
		t.Fatal(u, err)
	}
	re, im, err := PlasmaRefractiveIndexU(nil, Measured{Value: 1e18, StdDev: 1e16}, Exact(1e9), Exact(1e9))
	if err != nil || re.StdDev <= 0 || im.StdDev <= 0 {
		t.Fatal(re, im, err)
	}
	if _, _, err := PlasmaRefractiveIndexU(nil, Exact(1e18), Exact(0), Exact(0)); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
	if _, err := ElectronDensityU(nil, Exact(8000), Exact(1e4), Exact(14.534), Measured{Value: 2.25, StdDev: math.NaN()}); !errors.Is(err, ErrBadStdDev) {
		t.Fatal(err)
	}
	// Bad correlation and bad shape.
	if _, err := LayerAttenuationDbPropagate(nil, []float64{1e18, 1e9, 1e9, 1}, ones(4), [][]float64{{2}}); !errors.Is(err, ErrBadCorrelation) {
		t.Fatal(err)
	}
	if _, err := DebyeLengthPropagate(nil, []float64{6000}, ones(1), nil); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
	// Full positive correlation of mass and gravity: no cancellation in d = sqrt(2 m g / ...), the sd adds.
	p, err := DescentRatePropagate([]float64{100, 9.8, 1.2, 40}, []float64{1, 0.1, 0, 0}, [][]float64{{1, 1, 0, 0}, {1, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}})
	if err != nil || p.Output.StdDev <= 0 {
		t.Fatal(p, err)
	}
	// A bad setting stops the plasma forms.
	bad := DefaultSettings()
	bad.VacuumPermittivity = Measured{Value: -1}
	if _, err := PlasmaFrequencyPropagate(&bad, []float64{1e18}, ones(1), nil); !errors.Is(err, ErrBadSetting) {
		t.Fatal(err)
	}
}

func TestOverflowAndZeroDeviationKeepUncertainty(t *testing.T) {
    ranges := []interval{open(math.Inf(-1), math.Inf(1)), open(math.Inf(-1), math.Inf(1))}
    names := []string{"first", "second"}
    p, err := propagate(0, []float64{1e200, 1}, []float64{1, 1}, []float64{0, 1}, nil, ranges, names, 0)
    if err != nil || p.Output.StdDev != 1 {
        t.Fatalf("zero deviation: got %v, %v", p.Output.StdDev, err)
    }
    correlation := [][]float64{{1, -0.5}, {-0.5, 1}}
    p, err = propagate(0, []float64{1e200, 1e200}, []float64{1, 1}, []float64{1, 1}, correlation, ranges, names, 0)
    if err != nil || math.Abs(p.Output.StdDev/1e200-1) > 1e-15 {
        t.Fatalf("correlated overflow: got %v, %v", p.Output.StdDev, err)
    }
    p, err = propagate(0, []float64{3, 4}, []float64{1, 1}, []float64{1, 1}, nil, ranges, names, 0)
    if err != nil || p.Output.StdDev != 5 {
        t.Fatalf("ordinary: got %v, %v", p.Output.StdDev, err)
    }
}
