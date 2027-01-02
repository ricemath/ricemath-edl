package edl

import (
	"fmt"
	"math"
	"os"
	"reflect"
	"strconv"
	"strings"
	"testing"
)

// randomRustLimit is the largest relative difference between Go and the Rust result of the table. It is
// replayTolerance, the limit of the fixture tests of this package for the same functions.
const randomRustLimit = replayTolerance

// randomTinyAbsolute is the absolute difference that counts as equal when the Rust result is near zero
// (the same floor as the fixture tests of heating_test.go).
const randomTinyAbsolute = 1e-30

// randomMaxReports is the number of failed cases that the test prints before it stops printing.
const randomMaxReports = 10

type randomRow struct {
	name  string
	cells []string
}

func randomReadTable(path string) (seed string, rows []randomRow, err error) {
	raw, err := os.ReadFile(path)
	if err != nil {
		return "", nil, err
	}
	for i, line := range strings.Split(strings.TrimRight(string(raw), "\n"), "\n") {
		switch {
		case i == 0:
			if !strings.HasPrefix(line, "# seed ") {
				return "", nil, fmt.Errorf("the first line of %s is not `# seed N`", path)
			}
			seed = strings.TrimPrefix(line, "# seed ")
		case line == "" || strings.HasPrefix(line, "#"):
		default:
			c := strings.Split(line, "\t")
			rows = append(rows, randomRow{name: c[0], cells: c[1:]})
		}
	}
	return seed, rows, nil
}

func randomDouble(cell string) (float64, error) {
	hex, ok := strings.CutPrefix(cell, "d:")
	if !ok || len(hex) != 16 {
		return 0, fmt.Errorf("cell %q is not a d: cell", cell)
	}
	bits, err := strconv.ParseUint(hex, 16, 64)
	return math.Float64frombits(bits), err
}

func randomMeasured(cell string) (Measured, error) {
	body, ok := strings.CutPrefix(cell, "u:")
	parts := strings.Split(body, ",")
	if !ok || len(parts) != 2 {
		return Measured{}, fmt.Errorf("cell %q is not a u: cell", cell)
	}
	v, err := randomDouble(parts[0])
	if err != nil {
		return Measured{}, err
	}
	sd, err := randomDouble(parts[1])
	return Measured{Value: v, StdDev: sd}, err
}

// randomFind gives the Go function of a C name without the library start: the name with the module
// (`parachute_descent_rate`: `ParachuteDescentRate`) or without it (`DescentRate`).
func randomFind(name string) (fn reflect.Value, goName string, ok bool) {
	parts := strings.SplitN(name, "_", 2)
	candidates := []string{pascal(name)}
	if len(parts) == 2 {
		candidates = append(candidates, pascal(parts[1]))
	}
	for _, c := range candidates {
		if f, found := randomRegistry[c]; found {
			return reflect.ValueOf(f), c, true
		}
	}
	return reflect.Value{}, "", false
}

// randomCall calls fn with the cells of a row. skip is true when the function is not one that a table
// row can call (another argument type or result shape).
func randomCall(fn reflect.Value, cells []string) (result []reflect.Value, skip bool, err error) {
	ft := fn.Type()
	var args []reflect.Value
	next := 0
	for i := 0; i < ft.NumIn(); i++ {
		switch ft.In(i) {
		case reflect.TypeOf((*Settings)(nil)):
			s := DefaultSettings()
			args = append(args, reflect.ValueOf(&s))
		case reflect.TypeOf(float64(0)):
			if next >= len(cells) {
				return nil, true, nil
			}
			v, e := randomDouble(cells[next])
			if e != nil {
				return nil, true, nil
			}
			args = append(args, reflect.ValueOf(v))
			next++
		case reflect.TypeOf(Measured{}):
			if next >= len(cells) {
				return nil, true, nil
			}
			m, e := randomMeasured(cells[next])
			if e != nil {
				return nil, true, nil
			}
			args = append(args, reflect.ValueOf(m))
			next++
		default:
			return nil, true, nil
		}
	}
	if ft.IsVariadic() || ft.NumOut() != 2 || next != len(cells)-1 {
		return nil, true, nil // the last cell of a row is the Rust result
	}
	out := fn.Call(args)
	if e, _ := out[1].Interface().(error); e != nil {
		return out, false, e
	}
	return out, false, nil
}

func randomClose(got, want float64) bool {
	if math.IsNaN(got) || math.IsNaN(want) {
		return math.IsNaN(got) && math.IsNaN(want)
	}
	return got == want || rel(got, want) <= randomRustLimit || math.Abs(got-want) <= randomTinyAbsolute
}

// TestRandomInputs reads the table of tools/random_check.py named by RICEMATH_RANDOM_TABLE and calls
// each function of the table that this package has, found by name: (a) the result must be the Rust result
// within randomRustLimit, and (b) the value of a `U` form must be the plain Go result at the same inputs.
// To repeat a failure: RICEMATH_RANDOM_SEED=<seed of the failure> with the same table tool.
func TestRandomInputs(t *testing.T) {
	path := os.Getenv("RICEMATH_RANDOM_TABLE")
	required := os.Getenv("RICEMATH_RANDOM_REQUIRED") == "1"
	if path == "" {
		if required {
			t.Fatal("RICEMATH_RANDOM_REQUIRED=1 and RICEMATH_RANDOM_TABLE is not set")
		}
		fmt.Println("random-input test: RICEMATH_RANDOM_TABLE is not set; test not run")
		return
	}
	seed, rows, err := randomReadTable(path)
	if err != nil {
		t.Fatalf("random table: %v", err)
	}
	repeat := "repeat with RICEMATH_RANDOM_SEED=" + seed
	reports, cases := 0, 0
	functions := map[string]bool{}
	report := func(format string, a ...any) {
		t.Helper()
		if reports < randomMaxReports {
			t.Errorf("seed %s: "+format+"\n%s", append(append([]any{seed}, a...), repeat)...)
		} else {
			t.Fail()
		}
		reports++
	}
	for _, row := range rows {
		fn, goName, found := randomFind(row.name)
		if !found || len(row.cells) == 0 {
			continue
		}
		out, skip, callErr := randomCall(fn, row.cells)
		if skip {
			continue
		}
		cases++
		functions[row.name] = true
		inputs := strings.Join(row.cells[:len(row.cells)-1], " ")
		want := row.cells[len(row.cells)-1]
		if callErr != nil {
			report("function %s inputs %s: Go gives the error %v, Rust gave %s", row.name, inputs, callErr, want)
			continue
		}
		switch got := out[0].Interface().(type) {
		case float64:
			w, e := randomDouble(want)
			if e != nil || !randomClose(got, w) {
				report("function %s inputs %s: Go %v, Rust %v, limit %g", row.name, inputs, got, w, randomRustLimit)
			}
		case bool:
			if (got && want != "i:1") || (!got && want != "i:0") {
				report("function %s inputs %s: Go %v, Rust %s", row.name, inputs, got, want)
			}
		case Uncertain:
			w, e := randomMeasured(want)
			if e != nil || !randomClose(got.Value, w.Value) || !randomClose(got.StdDev, w.StdDev) {
				report("function %s inputs %s: Go %v +/- %v, Rust %v +/- %v, limit %g", row.name, inputs,
					got.Value, got.StdDev, w.Value, w.StdDev, randomRustLimit)
			}
			plain, plainName, ok := randomFind(strings.TrimSuffix(row.name, "_u"))
			if !ok || !strings.HasSuffix(goName, "U") || plainName+"U" != goName {
				continue
			}
			var nominal []string
			for _, c := range row.cells[:len(row.cells)-1] {
				m, e := randomMeasured(c)
				if e != nil {
					t.Fatalf("random table: %v", e)
				}
				nominal = append(nominal, fmt.Sprintf("d:%016x", math.Float64bits(m.Value)))
			}
			nominal = append(nominal, want)
			pout, pskip, perr := randomCall(plain, nominal)
			if pskip {
				continue
			}
			if perr != nil {
				report("function %s inputs %s: the plain function gives the error %v", row.name, inputs, perr)
			} else if pv, _ := pout[0].Interface().(float64); math.Float64bits(pv) != math.Float64bits(got.Value) {
				report("function %s inputs %s: value of the form %v, plain function %v", row.name, inputs, got.Value, pv)
			}
		}
	}
	if required && cases == 0 {
		t.Fatalf("RICEMATH_RANDOM_REQUIRED=1 and the table has no case for this package; %s", repeat)
	}
	t.Logf("random-input test: seed %s, %d cases, %d functions", seed, cases, len(functions))
}
