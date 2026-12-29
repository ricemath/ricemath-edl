package edl

import (
	"errors"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-edl/go/internal/fixture"
)

func TestConfigCasesReplay(t *testing.T) {
	cases, err := fixture.ConfigCases(root(t))
	if err != nil || len(cases) == 0 {
		t.Fatalf("no config cases: %v", err)
	}
	for _, c := range cases {
		t.Run(c.ID, func(t *testing.T) {
			s := DefaultSettings()
			var n int
			var err error
			if c.Form == "yaml" {
				n, err = s.ApplyYAML(c.Text)
			} else {
				n, err = s.ApplyEnvText(c.Text)
			}
			if rest, ok := strings.CutPrefix(c.Expect, "ok "); ok {
				want, _ := strconv.Atoi(rest)
				if err != nil || n != want {
					t.Fatalf("got %d, %v; want ok %d", n, err, want)
				}
			} else {
				f := strings.Fields(c.Expect)
				line, _ := strconv.Atoi(f[2])
				var ce *ConfigError
				if !errors.As(err, &ce) || ce.Kind.String() != f[1] || ce.Line != line {
					t.Fatalf("got %v; want %s line %d", err, f[1], line)
				}
				if ce.End <= ce.Start || ce.End > len(c.Text) {
					t.Fatalf("bad byte range %d..%d", ce.Start, ce.End)
				}
			}
			for _, chk := range strings.Split(c.Checks, ";") {
				if chk == "" {
					continue
				}
				key, rest, _ := strings.Cut(chk, "=")
				f := strings.Fields(rest)
				v, _ := strconv.ParseFloat(f[0], 64)
				sd, _ := strconv.ParseFloat(f[1], 64)
				got, ok := s.Get(key)
				if !ok || got.Value != v || got.StdDev != sd {
					t.Fatalf("%s: got %v, want %g %g", key, got, v, sd)
				}
			}
		})
	}
}

func TestDefaultsEqualSpec(t *testing.T) {
	s := DefaultSettings()
	if g, _ := s.Get("constants.speed_of_light"); g.Value != 299792458 {
		t.Fatal(g)
	}
	if g, _ := s.Get("standard_gravity"); g.Value != 9.80665 || g.StdDev != 0 {
		t.Fatal(g)
	}
	if len(SettingsInfo()) != 3 || !strings.Contains(Describe(), "vacuum_permittivity") {
		t.Fatal("describe")
	}
	if err := s.Validate(); err != nil {
		t.Fatal(err)
	}
}

func TestYAMLRoundTripAndFingerprint(t *testing.T) {
	d := DefaultSettings()
	back, err := SettingsFromYAML(d.YAML())
	if err != nil || back != d {
		t.Fatalf("round trip of defaults: %v", err)
	}
	c := d
	if err := c.Set("constants.speed_of_light", Exact(3e8)); err != nil {
		t.Fatal(err)
	}
	if err := c.Set("vacuum_permittivity_sd", Exact(1e-20)); err != nil {
		t.Fatal(err)
	}
	if err := c.SetFraction("constants.gravitational_constant", 1, 3); err != nil {
		t.Fatal(err)
	}
	back, err = SettingsFromYAML(c.YAML())
	if err != nil || back != c {
		t.Fatalf("round trip of changed values: %v\n%s", err, c.YAML())
	}
	if c.Fingerprint() == d.Fingerprint() || d.Fingerprint() != DefaultSettings().Fingerprint() {
		t.Fatal("fingerprint")
	}
}

func TestSetErrorsAndEnvVar(t *testing.T) {
	s := DefaultSettings()
	var ce *ConfigError
	for _, err := range []error{
		s.Set("nope", Exact(1)), s.Set("standard_gravity", Exact(-1)),
		s.Set("standard_gravity_sd", Exact(-1)), s.SetNamed("constants", "none"),
		s.SetNamed("standard_gravity", "x"), s.SetFraction("standard_gravity", 1, 0),
	} {
		if !errors.As(err, &ce) || ce.Line != 0 {
			t.Fatalf("got %v", err)
		}
	}
	if err := s.SetNamed("constants", "codata2022_iau2015"); err != nil {
		t.Fatal(err)
	}
	if ok, err := s.ApplyEnvVar("PATH", "/bin"); ok || err != nil {
		t.Fatal(ok, err)
	}
	if ok, err := s.ApplyEnvVar("RICEMATH_EDL_STANDARD_GRAVITY", "9.8"); !ok || err != nil {
		t.Fatal(ok, err)
	}
	if g, _ := s.Get("standard_gravity"); g.Value != 9.8 {
		t.Fatal(g)
	}
	bad := s
	bad.StandardGravity.Value = -1
	if _, err := PlasmaFrequencyWith(&bad, 1); err != nil {
		t.Fatal("a setting that the plasma functions do not read must not stop them")
	}
	bad.Constants, _ = ConstantsByKey("codata2022_iau2015")
	bad.VacuumPermittivity.Value = 0
	if _, err := PlasmaFrequencyWith(&bad, 1); !errors.Is(err, ErrBadSetting) {
		t.Fatal(err)
	}
}
