package edl

import (
	"fmt"
	"strconv"
	"strings"
)

const (
	section = "edl"
	prefix  = "RICEMATH_EDL_"
)

// ConfigKind says what is wrong with a settings call or a config text.
type ConfigKind int

// The kinds of config error (spec/settings.md section 3.4).
const (
	ConfigUnknownKey ConfigKind = iota + 1
	ConfigUnknownSet
	ConfigBadNumber
	ConfigOutOfRange
	ConfigNegativeStdDev
	ConfigBadSyntax
	ConfigTooDeep
	ConfigDuplicateKey
	ConfigDuplicateSection
	ConfigNotSupported
)

var configText = map[ConfigKind]string{
	ConfigUnknownKey:       "unknown key",
	ConfigUnknownSet:       "unknown set name",
	ConfigBadNumber:        "not a finite number",
	ConfigOutOfRange:       "value is outside its range",
	ConfigNegativeStdDev:   "standard deviation is negative",
	ConfigBadSyntax:        "text is not in the accepted form",
	ConfigTooDeep:          "block is nested too deep",
	ConfigDuplicateKey:     "key occurs two times",
	ConfigDuplicateSection: "section occurs two times",
	ConfigNotSupported:     "YAML form is not supported",
}

// String gives the name of the kind, for example "UnknownKey".
func (k ConfigKind) String() string {
	names := []string{"", "UnknownKey", "UnknownSet", "BadNumber", "OutOfRange", "NegativeStdDev",
		"BadSyntax", "TooDeep", "DuplicateKey", "DuplicateSection", "NotSupported"}
	if int(k) < len(names) {
		return names[k]
	}
	return "Unknown"
}

// ConfigError is an error of a settings call. Line is the line number (first line 1; 0 for a call of Set)
// and Start, End are the byte range of the key or value that is wrong.
type ConfigError struct {
	Kind             ConfigKind
	Line, Start, End int
}

func (e *ConfigError) Error() string {
	return fmt.Sprintf("line %d: %s", e.Line, configText[e.Kind])
}

// Is makes errors.Is(err, ErrConfigBadNumber) style tests possible with a ConfigError of the same kind.
func (e *ConfigError) Is(target error) bool {
	t, ok := target.(*ConfigError)
	return ok && t.Kind == e.Kind
}

// seg is a part of the text with its byte offset.
type seg struct {
	s   string
	off int
}

func (g seg) sub(i, j int) seg { return seg{g.s[i:j], g.off + i} }

func errAt(kind ConfigKind, line int, part seg) *ConfigError {
	return &ConfigError{Kind: kind, Line: line, Start: part.off, End: part.off + len(part.s)}
}

type item struct {
	idx        int
	kind       itemKind
	key, value seg
	line       int
}

func (it item) err(kind ConfigKind, onKey bool) *ConfigError {
	if onKey {
		return errAt(kind, it.line, it.key)
	}
	return errAt(kind, it.line, it.value)
}

func parseNumber(s string) (float64, bool) {
	if strings.Contains(s, "/") {
		return parseFraction(s)
	}
	if s == "" || strings.Trim(s, "0123456789+-.eE") != "" {
		return 0, false
	}
	v, err := strconv.ParseFloat(s, 64)
	if err != nil || !isFinite(v) {
		return 0, false
	}
	return v, true
}

func allDigits(d string) bool {
	return d != "" && strings.Trim(d, "0123456789") == ""
}

func parseFraction(s string) (float64, bool) {
	p, q, _ := strings.Cut(s, "/")
	r, negative := strings.CutPrefix(p, "-")
	digits := strings.TrimPrefix(r, "+")
	if !allDigits(digits) || !allDigits(q) {
		return 0, false
	}
	num, err := strconv.ParseInt(digits, 10, 64)
	if err != nil {
		return 0, false
	}
	den, err := strconv.ParseInt(q, 10, 64)
	if err != nil {
		return 0, false
	}
	if negative {
		num = -num
	}
	return fraction(num, den)
}

func applyItem(work *Settings, it item) error {
	e := table[it.idx]
	switch {
	case e.isSet && it.kind == kindSelect:
		c, ok := ConstantsByKey(it.value.s)
		if !ok {
			return it.err(ConfigUnknownSet, false)
		}
		work.Constants = c
		return nil
	case !e.isSet && it.kind == kindValue:
		v, ok := parseNumber(it.value.s)
		if !ok {
			return it.err(ConfigBadNumber, false)
		}
		if !positive.contains(v) {
			return it.err(ConfigOutOfRange, false)
		}
		*e.get(work) = Exact(v)
		return nil
	case !e.isSet && it.kind == kindSd:
		v, ok := parseNumber(it.value.s)
		if !ok {
			return it.err(ConfigBadNumber, false)
		}
		if v < 0 {
			return it.err(ConfigNegativeStdDev, false)
		}
		e.get(work).StdDev = v
		return nil
	}
	return it.err(ConfigUnknownKey, true)
}

func run(settings *Settings, items []item, checkDuplicates bool) (int, error) {
	if checkDuplicates {
		for i, it := range items {
			for _, earlier := range items[:i] {
				if earlier.idx == it.idx && earlier.kind == it.kind {
					return 0, it.err(ConfigDuplicateKey, true)
				}
			}
		}
	}
	work := *settings
	for _, pass := range []itemKind{kindSelect, kindValue, kindSd} {
		for _, it := range items {
			if it.kind == pass {
				if err := applyItem(&work, it); err != nil {
					return 0, err
				}
			}
		}
	}
	*settings = work
	return len(items), nil
}

type line struct {
	no  int
	raw seg
}

func splitLines(text string) []line {
	var out []line
	pos, no := 0, 0
	for pos < len(text) {
		rest := text[pos:]
		n := strings.IndexByte(rest, '\n')
		raw, adv := rest, len(rest)
		if n >= 0 {
			raw, adv = rest[:n], n+1
		}
		no++
		out = append(out, line{no, seg{strings.TrimSuffix(raw, "\r"), pos}})
		pos += adv
	}
	return out
}

func leading(raw string) int { return len(raw) - len(strings.TrimLeft(raw, " \t")) }

type parsed struct {
	indent     int
	key, value seg
}

func parseLine(no int, raw seg) (*parsed, error) {
	lead := leading(raw.s)
	content := raw.sub(lead, len(raw.s))
	if content.s == "" || strings.HasPrefix(content.s, "#") {
		return nil, nil
	}
	if strings.Contains(raw.s[:lead], "\t") {
		return nil, errAt(ConfigBadSyntax, no, raw.sub(0, lead))
	}
	if content.s == "-" || strings.HasPrefix(content.s, "- ") {
		return nil, errAt(ConfigNotSupported, no, content)
	}
	b := content.s
	colon := -1
	for i := 0; i < len(b); i++ {
		if b[i] == ':' && (i+1 == len(b) || b[i+1] == ' ') {
			colon = i
			break
		}
	}
	if colon < 0 {
		return nil, errAt(ConfigBadSyntax, no, content)
	}
	key := content.sub(0, len(strings.TrimRight(b[:colon], " \t")))
	if key.s == "" || strings.ContainsAny(key.s, " #") {
		return nil, errAt(ConfigBadSyntax, no, content)
	}
	if strings.ContainsRune("&*!?[{\"'", rune(key.s[0])) {
		return nil, errAt(ConfigNotSupported, no, key)
	}
	restStart := colon + 1
	for restStart < len(b) && b[restStart] == ' ' {
		restStart++
	}
	rest := content.sub(restStart, len(b))
	var value seg
	switch {
	case rest.s == "" || strings.HasPrefix(rest.s, "#"):
		value = rest.sub(0, 0)
	case rest.s[0] == '"' || rest.s[0] == '\'':
		quote := rest.s[0]
		end := strings.IndexByte(rest.s[1:], quote)
		if end < 0 {
			return nil, errAt(ConfigBadSyntax, no, rest)
		}
		after := rest.sub(1+end+1, len(rest.s))
		t := strings.TrimLeft(after.s, " ")
		if t != "" && (len(t) == len(after.s) || !strings.HasPrefix(t, "#")) {
			return nil, errAt(ConfigBadSyntax, no, after)
		}
		if end == 0 {
			return nil, errAt(ConfigBadSyntax, no, rest)
		}
		value = rest.sub(1, 1+end)
	case strings.ContainsRune("{[&*!|>%@", rune(rest.s[0])):
		token, _, _ := strings.Cut(rest.s, " ")
		return nil, errAt(ConfigNotSupported, no, rest.sub(0, len(token)))
	default:
		end := strings.Index(rest.s, " #")
		if end < 0 {
			end = len(rest.s)
		}
		token := rest.sub(0, len(strings.TrimRight(rest.s[:end], " ")))
		if strings.ContainsAny(token.s, " \t") && !strings.Contains(token.s, "/") {
			return nil, errAt(ConfigBadSyntax, no, token)
		}
		value = token
	}
	return &parsed{indent: lead, key: key, value: value}, nil
}

func yamlItems(text string) ([]item, error) {
	lines := splitLines(text)
	var items []item
	inSection, seen := false, false
	parent, parentIndent, hasParent := "", 0, false
	deeper := func(from, indent int) (int, seg, bool) {
		for _, l := range lines[from:] {
			content := strings.TrimLeft(l.raw.s, " \t")
			if content == "" || strings.HasPrefix(content, "#") {
				continue
			}
			if leading(l.raw.s) > indent {
				return l.no, l.raw.sub(leading(l.raw.s), len(l.raw.s)), true
			}
			return 0, seg{}, false
		}
		return 0, seg{}, false
	}
	for li, l := range lines {
		no, raw := l.no, l.raw
		lead := leading(raw.s)
		content := raw.s[lead:]
		if content == "" || strings.HasPrefix(content, "#") {
			continue
		}
		if lead == 0 {
			hasParent = false
			r, ok := strings.CutPrefix(content, section)
			r = strings.TrimLeft(r, " ")
			inSection = ok && strings.HasPrefix(r, ":") && (len(r) == 1 || r[1] == ' ')
			if inSection {
				if seen {
					return nil, errAt(ConfigDuplicateSection, no, raw.sub(0, len(section)))
				}
				seen = true
				p, err := parseLine(no, raw)
				if err != nil {
					return nil, err
				}
				if p != nil && p.value.s != "" {
					return nil, errAt(ConfigBadSyntax, no, p.value)
				}
			}
			continue
		}
		if !inSection {
			continue
		}
		p, err := parseLine(no, raw)
		if err != nil {
			return nil, err
		}
		if p == nil {
			continue
		}
		inBlock := hasParent && p.indent > parentIndent
		if !inBlock {
			hasParent = false
		}
		if p.value.s == "" {
			n, c, ok := deeper(li+1, p.indent)
			if inBlock {
				if ok {
					return nil, errAt(ConfigTooDeep, n, c)
				}
				return nil, errAt(ConfigBadSyntax, no, p.key)
			}
			if ok {
				parent, parentIndent, hasParent = p.key.s, p.indent, true
				continue
			}
			return nil, errAt(ConfigBadSyntax, no, p.key)
		}
		var sp spec
		selectOnly := false
		switch {
		case inBlock && p.key.s == "set":
			sp, selectOnly = spec{plain: parent}, true
		case inBlock:
			sp = spec{nested: true, parent: parent, child: p.key.s}
		default:
			sp = spec{plain: p.key.s}
		}
		idx, kind, ok := resolve(sp)
		if !ok || (selectOnly && kind != kindSelect) {
			return nil, errAt(ConfigUnknownKey, no, p.key)
		}
		items = append(items, item{idx, kind, p.key, p.value, no})
	}
	return items, nil
}

func envItem(no int, name, value seg) (item, error) {
	idx, kind, ok := resolve(spec{env: true, plain: name.s[len(prefix):]})
	if !ok {
		return item{}, errAt(ConfigUnknownKey, no, name)
	}
	return item{idx, kind, name, value, no}, nil
}

func unquote(v seg) seg {
	for _, q := range []string{`"`, "'"} {
		if len(v.s) >= 2 && strings.HasPrefix(v.s, q) && strings.HasSuffix(v.s, q) {
			return v.sub(1, len(v.s)-1)
		}
	}
	return v
}

func trimSeg(g seg) seg {
	left := len(g.s) - len(strings.TrimLeft(g.s, " \t"))
	right := len(strings.TrimRight(g.s, " \t"))
	if right < left {
		right = left
	}
	return g.sub(left, right)
}

func envItems(text string) ([]item, error) {
	var items []item
	for _, l := range splitLines(text) {
		ln := trimSeg(l.raw)
		if ln.s == "" || strings.HasPrefix(ln.s, "#") {
			continue
		}
		if r, ok := strings.CutPrefix(ln.s, "export "); ok {
			ln = trimSeg(ln.sub(len(ln.s)-len(r), len(ln.s)))
		}
		eq := strings.IndexByte(ln.s, '=')
		if eq < 0 {
			if strings.HasPrefix(ln.s, prefix) {
				return nil, errAt(ConfigBadSyntax, l.no, ln)
			}
			continue
		}
		name := trimSeg(ln.sub(0, eq))
		if !strings.HasPrefix(name.s, prefix) {
			continue
		}
		it, err := envItem(l.no, name, unquote(trimSeg(ln.sub(eq+1, len(ln.s)))))
		if err != nil {
			return nil, err
		}
		items = append(items, it)
	}
	return items, nil
}

// ApplyYAML applies the section "edl" of a YAML text and gives the number of lines that it applied.
// It changes nothing when it returns an error.
func (s *Settings) ApplyYAML(text string) (int, error) {
	items, err := yamlItems(text)
	if err != nil {
		return 0, err
	}
	return run(s, items, true)
}

// ApplyEnvText applies the text of a .env file and gives the number of lines that it applied.
func (s *Settings) ApplyEnvText(text string) (int, error) {
	items, err := envItems(text)
	if err != nil {
		return 0, err
	}
	return run(s, items, false)
}

// ApplyEnvVar applies one environment variable. It gives false when the name is not for this library.
func (s *Settings) ApplyEnvVar(name, value string) (bool, error) {
	if !strings.HasPrefix(name, prefix) {
		return false, nil
	}
	it, err := envItem(1, seg{name, 0}, seg{value, 0})
	if err != nil {
		return false, err
	}
	if _, err := run(s, []item{it}, false); err != nil {
		return false, err
	}
	return true, nil
}

// ApplyEnviron applies each variable of the form NAME=value of a list such as os.Environ().
func (s *Settings) ApplyEnviron(environ []string) (int, error) {
	n := 0
	for _, e := range environ {
		name, value, ok := strings.Cut(e, "=")
		if !ok {
			continue
		}
		done, err := s.ApplyEnvVar(name, value)
		if err != nil {
			return n, err
		}
		if done {
			n++
		}
	}
	return n, nil
}

// SettingsFromYAML gives the default settings with the YAML text applied.
func SettingsFromYAML(text string) (Settings, error) {
	s := DefaultSettings()
	if _, err := s.ApplyYAML(text); err != nil {
		return Settings{}, err
	}
	return s, nil
}

// SettingsFromFile gives the default settings with the YAML file applied.
func SettingsFromFile(path string) (Settings, error) {
	text, err := readFile(path)
	if err != nil {
		return Settings{}, err
	}
	return SettingsFromYAML(text)
}

func sigDigits(v float64) int {
	t := strconv.FormatFloat(v, 'e', -1, 64)
	mant, _, _ := strings.Cut(t, "e")
	n := 0
	for i := 0; i < len(mant); i++ {
		if mant[i] >= '0' && mant[i] <= '9' {
			n++
		}
	}
	return n
}

func numberText(v, sd float64) string {
	if sd == 0 && isFinite(v) && v != float64(int64(v)) && sigDigits(absf(v)) > 15 {
		for q := int64(2); q <= 100000; q++ {
			scaled := v * float64(q)
			p := roundf(scaled)
			if absf(p-scaled) < 0.5 && absf(p) <= 9.0e15 {
				if r, ok := fraction(int64(p), q); ok && r == v {
					return fmt.Sprintf("%d/%d", int64(p), q)
				}
			}
		}
	}
	return strconv.FormatFloat(v, 'f', -1, 64)
}

// YAML writes the full settings as config text (spec/settings.md section 3.3).
func (s Settings) YAML() string {
	var b strings.Builder
	b.WriteString(section + ":\n")
	for _, e := range table {
		if e.isSet {
			fmt.Fprintf(&b, "  %s:  # %s\n", e.key, s.Constants.Key)
			if _, ok := ConstantsByKey(s.Constants.Key); ok {
				fmt.Fprintf(&b, "    set: %s  # %s\n", s.Constants.Key, s.Constants.Key)
			}
			continue
		}
		v := *e.get(&s)
		if name, ok := strings.CutPrefix(e.key, "constants."); ok {
			fmt.Fprintf(&b, "    %s: %s  # %s\n", name, numberText(v.Value, v.StdDev), s.Constants.Key)
			if v.StdDev != 0 {
				fmt.Fprintf(&b, "    %s_sd: %s  # %s\n", name, strconv.FormatFloat(v.StdDev, 'f', -1, 64), s.Constants.Key)
			}
			continue
		}
		fmt.Fprintf(&b, "  %s: %s\n", e.key, numberText(v.Value, v.StdDev))
		if v.StdDev != 0 {
			fmt.Fprintf(&b, "  %s_sd: %s\n", e.key, strconv.FormatFloat(v.StdDev, 'f', -1, 64))
		}
	}
	return b.String()
}

// Fingerprint is FNV-1a (64 bit) of the bytes of YAML(). It is not a security hash.
func (s Settings) Fingerprint() uint64 {
	h := uint64(0xcbf29ce484222325)
	for _, c := range []byte(s.YAML()) {
		h ^= uint64(c)
		h *= 0x100000001b3
	}
	return h
}
