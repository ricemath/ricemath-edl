// Package fixture reads the reference data of the repository in place: tests/data/*.tsv,
// spec/config_cases.tsv and the C header. It does not copy any of it.
package fixture

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
)

// Root finds the repository folder: the first folder above dir that has spec/settings.md.
func Root(dir string) (string, error) {
	for {
		if _, err := os.Stat(filepath.Join(dir, "spec", "settings.md")); err == nil {
			return dir, nil
		}
		up := filepath.Dir(dir)
		if up == dir {
			return "", errors.New("fixture: the repository folder was not found")
		}
		dir = up
	}
}

// Row is a line of tests/data/<module>.tsv: the case name, the inputs, the value and the gradient.
type Row struct {
	Name     string
	Inputs   []float64
	Value    float64
	Gradient []float64
}

func floats(s string) ([]float64, error) {
	var out []float64
	for _, p := range strings.Split(s, ",") {
		if p == "" {
			continue
		}
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}

// Rows reads tests/data/<module>.tsv.
func Rows(root, module string) ([]Row, error) {
	text, err := os.ReadFile(filepath.Join(root, "tests", "data", module+".tsv"))
	if err != nil {
		return nil, err
	}
	var rows []Row
	for _, l := range strings.Split(strings.TrimSpace(string(text)), "\n") {
		c := strings.Split(l, "\t")
		if len(c) < 3 {
			return nil, errors.New("fixture: a line of " + module + ".tsv has fewer than 3 columns")
		}
		for len(c) < 4 {
			c = append(c, "")
		}
		var in []float64
		if !strings.Contains(c[1], "|") { // the row of a list input has no plain inputs
			var err error
			if in, err = floats(c[1]); err != nil {
				return nil, err
			}
		}
		v, err := strconv.ParseFloat(c[2], 64)
		if err != nil { // a row with a list in the value column has no single value
			v = math.NaN()
		}
		g, err := floats(c[3])
		if err != nil {
			return nil, err
		}
		rows = append(rows, Row{c[0], in, v, g})
	}
	return rows, nil
}

// ConfigCase is a line of spec/config_cases.tsv.
type ConfigCase struct {
	ID, Form, Text, Expect, Checks string
}

var unescape = strings.NewReplacer(`\n`, "\n", `\r`, "\r", `\t`, "\t")

// ConfigCases reads spec/config_cases.tsv; the text has its escapes replaced.
func ConfigCases(root string) ([]ConfigCase, error) {
	text, err := os.ReadFile(filepath.Join(root, "spec", "config_cases.tsv"))
	if err != nil {
		return nil, err
	}
	var out []ConfigCase
	for _, l := range strings.Split(string(text), "\n") {
		if l == "" || strings.HasPrefix(l, "#") {
			continue
		}
		c := strings.Split(l, "\t")
		for len(c) < 5 {
			c = append(c, "")
		}
		out = append(out, ConfigCase{c[0], c[1], unescape.Replace(c[2]), c[3], c[4]})
	}
	return out, nil
}

// Function is a function name of the C header with its module and its forms.
type Function struct {
	Module, Name                string
	HasWith, HasU, HasPropagate bool
}

var decl = regexp.MustCompile(`rm_edl_(entry|heating|parachute|plasma)_(\w+?)\(`)

// Header reads the function names of capi/include/ricemath_edl.h. A function is listed once, under its
// plain name, with a flag for each form that the header has (_with, _u, _propagate). The array forms
// (_batch) are not listed.
func Header(root string) ([]Function, error) {
	text, err := os.ReadFile(filepath.Join(root, "capi", "include", "ricemath_edl.h"))
	if err != nil {
		return nil, err
	}
	names := map[string]bool{}
	var order []string
	for _, m := range decl.FindAllStringSubmatch(string(text), -1) {
		k := m[1] + "." + m[2]
		if !names[k] {
			names[k] = true
			order = append(order, k)
		}
	}
	if len(order) == 0 {
		return nil, errors.New("fixture: no function in the C header")
	}
	suffixes := []string{"_propagate", "_with", "_batch", "_u"}
	base := func(k string) (string, string) {
		for _, suf := range suffixes {
			if strings.HasSuffix(k, suf) {
				return strings.TrimSuffix(k, suf), suf
			}
		}
		return k, ""
	}
	// A function is listed under its plain name, also when the header has only its other forms.
	index := map[string]int{}
	var out []Function
	for _, k := range order {
		b, suf := base(k)
		if suf == "_batch" {
			continue
		}
		i, ok := index[b]
		if !ok {
			mod, name, _ := strings.Cut(b, ".")
			i = len(out)
			index[b] = i
			out = append(out, Function{Module: mod, Name: name})
		}
		switch suf {
		case "_with":
			out[i].HasWith = true
		case "_u":
			out[i].HasU = true
		case "_propagate":
			out[i].HasPropagate = true
		}
	}
	return out, nil
}
