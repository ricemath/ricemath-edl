package edl

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-edl/go/internal/fixture"
)

func TestPlasmaReplay(t *testing.T) {
	rows, err := fixture.Rows(root(t), "plasma")
	if err != nil || len(rows) == 0 {
		t.Fatalf("no plasma rows: %v", err)
	}
	n := 0
	for _, r := range rows {
		if strings.HasPrefix(r.Name, "check_") || strings.HasPrefix(r.Name, "setting_") {
			continue
		}
		x := r.Inputs
		var got float64
		var err error
		switch r.Name {
		case "ionization_fraction":
			got, err = IonizationFraction(x[0], x[1], x[2], x[3])
		case "electron_density":
			got, err = ElectronDensity(x[0], x[1], x[2], x[3])
		case "plasma_frequency":
			got, err = PlasmaFrequency(x[0])
		case "critical_electron_density":
			got, err = CriticalElectronDensity(x[0])
		case "debye_length":
			got, err = DebyeLength(x[0], x[1])
		case "plasma_refractive_index_re":
			got, _, err = PlasmaRefractiveIndex(x[0], x[1], x[2])
		case "plasma_refractive_index_im":
			_, got, err = PlasmaRefractiveIndex(x[0], x[1], x[2])
		case "plasma_attenuation_db_per_m":
			got, err = PlasmaAttenuationDbPerM(x[0], x[1], x[2])
		case "layer_attenuation_db":
			got, err = LayerAttenuationDb(x[0], x[1], x[2], x[3])
		default:
			t.Fatalf("unknown row %s", r.Name)
		}
		if err != nil || rel(got, r.Value) > 1e-12 {
			t.Fatalf("%s %v: got %v (%v), want %v", r.Name, x, got, err, r.Value)
		}
		n++
	}
	if n < 25 {
		t.Fatalf("only %d rows replayed", n)
	}
}

func TestPlasmaChecks(t *testing.T) {
	f, err := PlasmaFrequency(1e18)
	if err != nil || rel(f, 8978662811.33) > 1e-11 {
		t.Fatal(f, err)
	}
	if b, err := IsBlackedOut(1e18, 1e9); err != nil || !b {
		t.Fatal(b, err)
	}
	if b, err := IsBlackedOut(1e10, 1e9); err != nil || b {
		t.Fatal(b, err)
	}
}

func TestPlasmaInvalidInputs(t *testing.T) {
	_, e1 := IonizationFraction(-1, 1e5, 13.6, 1)
	_, e2 := ElectronDensity(8000, 0, 13.6, 1)
	_, e3 := PlasmaFrequency(-1)
	_, e4 := CriticalElectronDensity(0)
	_, e5 := DebyeLength(6000, 0)
	_, _, e6 := PlasmaRefractiveIndex(1e18, 0, 0)
	_, e7 := PlasmaAttenuationDbPerM(1e18, 1e9, -1)
	_, e8 := LayerAttenuationDb(1e18, 1e9, 1e9, -1)
	_, e9 := IsBlackedOut(1e18, 0)
	_, e10 := PlasmaFrequency(1e300)
	for i, err := range []error{e1, e2, e3, e4, e5, e6, e7, e8, e9} {
		var pe *Error
		if !errors.Is(err, ErrOutOfRange) || !errors.As(err, &pe) || pe.Argument == "" {
			t.Fatalf("case %d: %v", i+1, err)
		}
	}
	if !errors.Is(e10, ErrNotFinite) && e10 != nil {
		t.Fatal(e10)
	}
	if _, err := PlasmaFrequency(math.NaN()); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
}
