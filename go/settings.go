package edl

import "strings"

// SettingInfo is one line of spec/settings.tsv.
type SettingInfo struct {
	Key, Unit, Citation, Locator string
	Exact                        bool
	Text                         string
}

const constantCount = 17

// Constants is a named set of physical and astronomical constants in SI units.
type Constants struct {
	Key string
	v   [constantCount]Measured
}

func fieldIndex(name string) int {
	for i, f := range constantFields {
		if f == name {
			return i
		}
	}
	return -1
}

// Get gives one constant by its field name, for example "speed_of_light".
func (c Constants) Get(name string) (Measured, bool) {
	i := fieldIndex(name)
	if i < 0 {
		return Measured{}, false
	}
	return c.v[i], true
}

func (c Constants) must(name string) Measured {
	m, _ := c.Get(name)
	return m
}

// ConstantsByKey finds a named set of constants.
func ConstantsByKey(key string) (Constants, bool) {
	set, ok := namedConstants[key]
	if !ok {
		return Constants{}, false
	}
	c := Constants{Key: key}
	for i, f := range constantFields {
		c.v[i] = set[f]
	}
	return c, true
}

// Settings holds the constants and choices that the functions use.
type Settings struct {
	Constants          Constants
	StandardGravity    Measured
	VacuumPermittivity Measured
}

// DefaultSettings gives the default settings.
func DefaultSettings() Settings {
	c, _ := ConstantsByKey(defaultConstantsKey)
	return Settings{Constants: c, StandardGravity: defaultStandardGravity, VacuumPermittivity: defaultVacuumPermittivity}
}

// SettingsInfo describes each setting, in the order of spec/settings.tsv.
func SettingsInfo() []SettingInfo { return append([]SettingInfo(nil), settingsInfo...) }

// Describe gives the text of SettingsInfo as lines: key, unit and what it is.
func Describe() string {
	var b strings.Builder
	for _, i := range settingsInfo {
		b.WriteString(i.Key + " [" + i.Unit + "]: " + i.Text + "\n")
	}
	return b.String()
}

type access struct {
	key   string
	isSet bool
	get   func(*Settings) *Measured
}

var table = buildTable()

func buildTable() []access {
	t := []access{{key: "constants", isSet: true}}
	for i, f := range constantFields {
		t = append(t, access{key: "constants." + f, get: func(s *Settings) *Measured { return &s.Constants.v[i] }})
	}
	t = append(t,
		access{key: "standard_gravity", get: func(s *Settings) *Measured { return &s.StandardGravity }},
		access{key: "vacuum_permittivity", get: func(s *Settings) *Measured { return &s.VacuumPermittivity }})
	return t
}

type itemKind int

const (
	kindSelect itemKind = iota
	kindValue
	kindSd
)

// spec is the text of a key as the three forms of input write it.
type spec struct {
	plain, parent, child string
	nested, env          bool
}

func (sp spec) matches(key string) bool {
	switch {
	case sp.env:
		return envMatches(sp.plain, key)
	case sp.nested:
		return key == sp.parent+"."+sp.child
	}
	return key == sp.plain
}

func (sp spec) stripSd() (spec, bool) {
	switch {
	case sp.env:
		s, ok := strings.CutSuffix(sp.plain, "_SD")
		sp.plain = s
		return sp, ok
	case sp.nested:
		s, ok := strings.CutSuffix(sp.child, "_sd")
		sp.child = s
		return sp, ok
	}
	s, ok := strings.CutSuffix(sp.plain, "_sd")
	sp.plain = s
	return sp, ok
}

func envMatches(rest, key string) bool {
	return strings.ToUpper(strings.ReplaceAll(key, ".", "__")) == rest
}

func resolve(sp spec) (int, itemKind, bool) {
	for i, e := range table {
		if sp.matches(e.key) {
			if e.isSet {
				return i, kindSelect, true
			}
			return i, kindValue, true
		}
	}
	stripped, ok := sp.stripSd()
	if !ok {
		return 0, 0, false
	}
	for i, e := range table {
		if !e.isSet && stripped.matches(e.key) {
			return i, kindSd, true
		}
	}
	return 0, 0, false
}

// Get reads a setting by key. The key "name_sd" gives the standard deviation as the value.
func (s Settings) Get(key string) (Measured, bool) {
	i, kind, ok := resolve(spec{plain: key})
	if !ok || kind == kindSelect {
		return Measured{}, false
	}
	m := *table[i].get(&s)
	if kind == kindSd {
		return Measured{Value: m.StdDev}, true
	}
	return m, true
}

// Set changes a setting by key.
func (s *Settings) Set(key string, value Measured) error {
	i, kind, ok := resolve(spec{plain: key})
	if !ok || kind == kindSelect {
		return &ConfigError{Kind: ConfigUnknownKey}
	}
	p := table[i].get(s)
	if kind == kindValue {
		if !positive.contains(value.Value) {
			return &ConfigError{Kind: ConfigOutOfRange}
		}
		*p = value
		return nil
	}
	if !isFinite(value.Value) || value.Value < 0 {
		return &ConfigError{Kind: ConfigNegativeStdDev}
	}
	p.StdDev = value.Value
	return nil
}

// SetFraction sets a setting to the exact fraction num/den.
func (s *Settings) SetFraction(key string, num, den int64) error {
	v, ok := fraction(num, den)
	if !ok {
		return &ConfigError{Kind: ConfigBadNumber}
	}
	return s.Set(key, Exact(v))
}

// SetNamed selects a named set, for example SetNamed("constants", "codata2022_iau2015").
func (s *Settings) SetNamed(key, setKey string) error {
	i, kind, ok := resolve(spec{plain: key})
	if !ok || kind != kindSelect || !table[i].isSet {
		return &ConfigError{Kind: ConfigUnknownKey}
	}
	c, found := ConstantsByKey(setKey)
	if !found {
		return &ConfigError{Kind: ConfigUnknownSet}
	}
	s.Constants = c
	return nil
}

// Validate checks that each value is finite and above 0, with a standard deviation that is not negative.
func (s Settings) Validate() error {
	for _, e := range table {
		if e.isSet {
			continue
		}
		v := *e.get(&s)
		if !positive.contains(v.Value) {
			return &ConfigError{Kind: ConfigOutOfRange}
		}
		if !isFinite(v.StdDev) || v.StdDev < 0 {
			return &ConfigError{Kind: ConfigNegativeStdDev}
		}
	}
	return nil
}

func fraction(num, den int64) (float64, bool) {
	const limit = int64(1) << 53
	abs := func(x int64) int64 {
		if x < 0 {
			return -x
		}
		return x
	}
	if den < 1 || abs(num) > limit || abs(den) > limit {
		return 0, false
	}
	return float64(num) / float64(den), true
}
