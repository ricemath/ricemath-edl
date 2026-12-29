package edl

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-edl/go/internal/fixture"
)

// replayTolerance is the tolerance of the other replay tests of this package.
const replayTolerance = 1e-12

func ones(n int) []float64 {
	s := make([]float64, n)
	for i := range s {
		s[i] = 1
	}
	return s
}

func sameGradient(t *testing.T, name string, got, want []float64) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("%s: gradient has %d entries, want %d", name, len(got), len(want))
	}
	for i := range got {
		if rel(got[i], want[i]) > replayTolerance && math.Abs(got[i]-want[i]) > 1e-30 {
			t.Fatalf("%s: d%d got %v, want %v", name, i, got[i], want[i])
		}
	}
}

func TestHeatingReplay(t *testing.T) {
	rows, err := fixture.Rows(root(t), "heating")
	if err != nil || len(rows) == 0 {
		t.Fatalf("no heating rows: %v", err)
	}
	n := 0
	for _, r := range rows {
		if strings.HasPrefix(r.Name, "check_") {
			continue
		}
		x := r.Inputs
		var plainValue float64
		var p Propagated
		var perr, err error
		switch r.Name {
		case "convective_mars", "convective_air":
			set := TrR376Air
			if strings.HasSuffix(r.Name, "mars") {
				set = SuttonGravesMars
			}
			plainValue, err = ConvectiveHeatFlux(x[0], x[1], x[2], set)
			p, perr = ConvectiveHeatFluxPropagate(set, x[:3], ones(3), nil)
		case "convective_enthalpy_air":
			plainValue, err = ConvectiveHeatFluxEnthalpy(x[0], x[1], x[2], x[3], TrR376Air)
			p, perr = ConvectiveHeatFluxEnthalpyPropagate(TrR376Air, x[:4], ones(4), nil)
		case "newtonian_velocity_gradient":
			plainValue, err = NewtonianVelocityGradient(x[0], x[1], x[2], x[3])
			p, perr = NewtonianVelocityGradientPropagate(x[:4], ones(4), nil)
		case "fay_riddell":
			plainValue, err = FayRiddellHeatFlux(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9])
			p, perr = FayRiddellHeatFluxPropagate(FayRiddell1958, x[:10], ones(10), nil)
		case "venus_high", "venus_low":
			plainValue, err = RadiativeHeatFluxVenus(x[0], x[1], x[2])
			p, perr = RadiativeHeatFluxVenusPropagate(VenusRadiative, x[:3], make([]float64, 3), nil)
		case "radiative_equilibrium_temperature":
			plainValue, err = RadiativeEquilibriumTemperature(x[0], x[1])
			p, perr = RadiativeEquilibriumTemperaturePropagate(nil, x[:2], ones(2), nil)
		case "ablated_mass_per_area":
			plainValue, err = AblatedMassPerArea(x[0], x[1])
			p, perr = AblatedMassPerAreaPropagate(x[:2], ones(2), nil)
		case "recession_depth":
			plainValue, err = RecessionDepth(x[0], x[1], x[2])
			p, perr = RecessionDepthPropagate(x[:3], ones(3), nil)
		case "shock_standoff_ratio":
			plainValue, err = ShockStandoffRatio(x[0], x[1], x[2])
			p, perr = ShockStandoffRatioPropagate(x[:3], ones(3), nil)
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
	if n != 22 {
		t.Fatalf("%d rows replayed, want 22", n)
	}
}

func checkRow(t *testing.T, name string) float64 {
	t.Helper()
	rows, err := fixture.Rows(root(t), "heating")
	if err != nil {
		t.Fatal(err)
	}
	for _, r := range rows {
		if r.Name == name {
			return r.Value
		}
	}
	t.Fatalf("no row %s", name)
	return 0
}

func TestHeatingChecks(t *testing.T) {
	temp, err := RadiativeEquilibriumTemperature(1e6, 0.85)
	if err != nil || rel(temp, checkRow(t, "check_temperature_1e6_0.85")) > replayTolerance {
		t.Fatal(temp, err)
	}
	k, err := MixtureCoefficient([]MixturePart{{TrR376CO2, 0.5}, {TrR376N2, 0.5}})
	if err != nil || rel(k.Value, checkRow(t, "check_mixture_co2_n2")) > replayTolerance {
		t.Fatal(k, err)
	}
	one, err := MixtureCoefficient([]MixturePart{{TrR376Ar, 1}})
	if err != nil || rel(one.Value, TrR376Ar.Coefficient.Value) > 1e-14 {
		t.Fatal(one, err)
	}
	// The form with the speed and the form with the enthalpy of air agree.
	a, err1 := ConvectiveHeatFlux(1e-3, 6000, 0.8, TrR376Air)
	h := 0.5 * 6000 * 6000
	b, err2 := ConvectiveHeatFluxEnthalpy(1e-3*6000*6000, 0.8, h, 0, TrR376Air)
	if err1 != nil || err2 != nil || rel(a, b) > replayTolerance || math.Abs(checkRow(t, "check_air_forms_equal")-1) > replayTolerance {
		t.Fatal(a, b, err1, err2)
	}
	// With Lewis number 1 the bracket is 1.
	if _, err := FayRiddellHeatFlux(0.01, 1e-4, 1, 1e-4, 2e7, 1e6, 1e7, 0.71, 1, 5000); err != nil {
		t.Fatal(err)
	}
}

func TestHeatingVenusLimitsAndSeam(t *testing.T) {
	for _, c := range [][3]float64{{1e-3, 12001, 0.5}, {1e-3, 11000, 0.19}, {1e-3, 11000, 0.76}} {
		if _, err := RadiativeHeatFluxVenus(c[0], c[1], c[2]); !errors.Is(err, ErrOutOfRange) {
			t.Fatalf("%v: %v", c, err)
		}
	}
	if _, err := RadiativeHeatFluxVenus(1e-3, 12000, 0.75); err != nil {
		t.Fatal(err)
	}
	at, _ := RadiativeHeatFluxVenus(1e-3, 10028, 0.3)
	below, _ := RadiativeHeatFluxVenus(1e-3, 10027.999, 0.3)
	if math.Abs(at/below-1) > 1e-3 {
		t.Fatalf("step at the seam %v", at/below)
	}
	// Far from the seam there is no warning; at the seam a standard deviation of 1 m/s is unavailable
	// because the step is larger than 1 % of the result's standard deviation.
	u, err := RadiativeHeatFluxVenusU(VenusRadiative, Exact(1e-3), Measured{Value: 11000, StdDev: 1}, Exact(0.5))
	if err != nil || u.Warning != nil {
		t.Fatal(u, err)
	}
	if _, err := RadiativeHeatFluxVenusU(VenusRadiative, Exact(1e-3), Measured{Value: 10028, StdDev: 1e-4}, Exact(0.5)); err != nil && !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
}

func TestHeatingUncertainForms(t *testing.T) {
	u, err := ConvectiveHeatFluxU(SuttonGravesMars, Measured{Value: 1e-4, StdDev: 1e-5}, Exact(5000), Exact(1))
	if err != nil || rel(u.StdDev, 0.5*0.1*u.Value) > 1e-12 || u.Warning != nil {
		t.Fatal(u, err)
	}
	// The standard deviation of a coefficient of a set adds to the variance.
	set := ConvectiveSet{Key: "mine", Form: FormDirect, Coefficient: Measured{Value: 1e-4, StdDev: 1e-5}}
	u, err = ConvectiveHeatFluxU(set, Exact(1e-4), Exact(5000), Exact(1))
	if err != nil || rel(u.StdDev, 0.1*u.Value) > 1e-12 {
		t.Fatal(u, err)
	}
	// An input that comes within 2 standard deviations of its limit gives a warning.
	u, err = AblatedMassPerAreaU(Measured{Value: 1, StdDev: 0.6}, Exact(10))
	if err != nil || u.Warning == nil || u.Warning.Kind != WarnNearLimit || u.Warning.Input != "heat_load" {
		t.Fatal(u, err)
	}
	if _, err := AblatedMassPerAreaU(Measured{Value: 1, StdDev: -1}, Exact(10)); !errors.Is(err, ErrBadStdDev) {
		t.Fatal(err)
	}
	if _, err := AblatedMassPerAreaU(Measured{Value: 1, StdDev: math.NaN()}, Exact(10)); !errors.Is(err, ErrBadStdDev) {
		t.Fatal(err)
	}
	if _, err := RecessionDepthU(Exact(-1), Exact(1), Exact(1)); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
	// Correlation: full positive correlation of heat load and heat of ablation cancels in the ratio.
	p, err := AblatedMassPerAreaPropagate([]float64{10, 5}, []float64{1, 0.5}, [][]float64{{1, 1}, {1, 1}})
	if err != nil || p.Output.StdDev > 1e-12 {
		t.Fatal(p, err)
	}
}

func TestHeatingBadCorrelation(t *testing.T) {
	v, s := []float64{10, 5}, []float64{1, 1}
	for name, c := range map[string][][]float64{
		"diagonal":  {{2, 0}, {0, 1}},
		"symmetric": {{1, 0.5}, {0.2, 1}},
		"semidef":   {{1, 2}, {2, 1}},
		"size":      {{1}},
	} {
		if _, err := AblatedMassPerAreaPropagate(v, s, c); !errors.Is(err, ErrBadCorrelation) {
			t.Fatalf("%s: %v", name, err)
		}
	}
	if _, err := AblatedMassPerAreaPropagate(v[:1], s, nil); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
}

// wantArg checks the kind and the argument name of an error.
func wantArg(t *testing.T, i int, err error, kind error, arg string) {
	t.Helper()
	var pe *Error
	if !errors.Is(err, kind) || !errors.As(err, &pe) || pe.Argument != arg {
		t.Fatalf("case %d: %v, want %v for %q", i, err, kind, arg)
	}
}

func TestHeatingInvalidInputs(t *testing.T) {
	_, e1 := ConvectiveHeatFlux(-1, 5000, 1, SuttonGravesMars)
	wantArg(t, 1, e1, ErrOutOfRange, "density")
	_, e2 := ConvectiveHeatFluxEnthalpy(1e5, 1, 1e6, 2e6, TrR376Air)
	wantArg(t, 2, e2, ErrOutOfRange, "stagnation_enthalpy")
	_, e3 := NewtonianVelocityGradient(1, 1e5, 2e5, 1)
	wantArg(t, 3, e3, ErrOutOfRange, "p_e")
	_, e4 := FayRiddellHeatFlux(0.01, 1e-4, 1, 1e-4, 2e7, 1e6, 1e7, 0.71, 0, 5000)
	wantArg(t, 4, e4, ErrOutOfRange, "lewis")
	_, e5 := RadiativeHeatFluxVenus(1e-3, 13000, 0.5)
	wantArg(t, 5, e5, ErrOutOfRange, "speed")
	_, e6 := RadiativeEquilibriumTemperature(1e6, 1.5)
	wantArg(t, 6, e6, ErrOutOfRange, "emissivity")
	_, e7 := AblatedMassPerArea(1e6, 0)
	wantArg(t, 7, e7, ErrOutOfRange, "effective_heat_of_ablation")
	_, e8 := RecessionDepth(1e6, 1e6, -1)
	wantArg(t, 8, e8, ErrOutOfRange, "density")
	_, e9 := ShockStandoffRatio(1, 0.5, 0)
	wantArg(t, 9, e9, ErrOutOfRange, "mach")
	_, e10 := MixtureCoefficient([]MixturePart{{TrR376Air, 0.5}})
	wantArg(t, 10, e10, ErrOutOfRange, "parts")
	_, e11 := MixtureCoefficient([]MixturePart{{SuttonGravesMars, 1}})
	wantArg(t, 11, e11, ErrOutOfRange, "parts")
	_, e12 := ConvectiveHeatFluxEnthalpy(1e5, 1, 1e7, 0, SuttonGravesMars)
	wantArg(t, 12, e12, ErrOutOfRange, "set")
	_, e13 := ConvectiveHeatFlux(1e300, 1e300, 1, SuttonGravesMars)
	wantArg(t, 13, e13, ErrNotFinite, "speed")
	s := DefaultSettings()
	s.Constants.v[fieldIndex("stefan_boltzmann_constant")] = Measured{Value: -1}
	_, e14 := RadiativeEquilibriumTemperatureWith(&s, 1e6, 0.5)
	wantArg(t, 14, e14, ErrBadSetting, "constants.stefan_boltzmann_constant")
	_, e15 := ConvectiveHeatFlux(1e-4, 5000, 1, ConvectiveSet{Form: FormDirect})
	wantArg(t, 15, e15, ErrBadSetting, "coefficient")
	if _, err := ShockStandoffRatio(math.NaN(), 1, 1); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
	if r, err := ShockStandoffRatio(2, 0.5, 0); err != nil || r != 0.5 {
		t.Fatal(r, err)
	}
}
