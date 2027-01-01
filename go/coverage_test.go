package edl

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"sort"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-edl/go/internal/fixture"
)

// openModules is the one list of the modules of the C header that this package does not have whole.
// TestCoverage fails for a missing function of a module that is not on this list, and for a module
// on this list that has all its functions (remove it from the list then).
// The list is empty: each module has all its functions. A new module of the header fails TestCoverage
// until its Go functions exist or it is put on this list.
var openModules = []string{}

func pascal(s string) string {
	var b strings.Builder
	for _, p := range strings.Split(s, "_") {
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

func exportedFuncs(t *testing.T) map[string]bool {
	t.Helper()
	fs := token.NewFileSet()
	pkgs, err := parser.ParseDir(fs, ".", func(i os.FileInfo) bool {
		return !strings.HasSuffix(i.Name(), "_test.go")
	}, 0)
	if err != nil {
		t.Fatal(err)
	}
	out := map[string]bool{}
	for _, p := range pkgs {
		for _, f := range p.Files {
			for _, d := range f.Decls {
				if fn, ok := d.(*ast.FuncDecl); ok && fn.Recv == nil && fn.Name.IsExported() {
					out[fn.Name.Name] = true
				}
			}
		}
	}
	return out
}

// missingByModule counts each function of the header by its full name: the plain name and each of the
// forms With, U, Propagate and Batch that the header has.
func missingByModule(funcs []fixture.Function, have map[string]bool) map[string][]string {
	missing := map[string][]string{}
	for _, f := range funcs {
		name := pascal(f.Name)
		want := []string{name}
		if f.HasBatch {
			want = append(want, name+"Batch")
		}
		if f.HasWith {
			want = append(want, name+"With")
		}
		if f.HasU {
			want = append(want, name+"U")
		}
		if f.HasPropagate {
			want = append(want, name+"Propagate")
		}
		for _, w := range want {
			if !have[w] {
				missing[f.Module] = append(missing[f.Module], f.Module+"."+w)
			}
		}
	}
	return missing
}

func TestCoverage(t *testing.T) {
	funcs, err := fixture.Header(root(t))
	if err != nil || len(funcs) == 0 {
		t.Fatalf("no function in the C header: %v", err)
	}
	missing := missingByModule(funcs, exportedFuncs(t))
	open := map[string]bool{}
	for _, m := range openModules {
		open[m] = true
	}
	modules := map[string]bool{}
	for _, f := range funcs {
		modules[f.Module] = true
	}
	var names []string
	for m := range modules {
		names = append(names, m)
	}
	sort.Strings(names)
	for _, m := range names {
		switch {
		case !open[m] && len(missing[m]) > 0:
			t.Errorf("module %s is not on the list of open modules, and these functions have no Go function: %s",
				m, strings.Join(missing[m], ", "))
		case open[m] && len(missing[m]) == 0:
			t.Errorf("module %s is complete: remove it from openModules", m)
		case open[m]:
			t.Logf("open module %s: %d functions are not in Go yet", m, len(missing[m]))
		}
	}
	for m := range open {
		if !modules[m] {
			t.Errorf("openModules names %s, which is not a module of the header", m)
		}
	}
}

// TestCoverageFailsForAMissingFunction removes each function of the heating module in turn and checks
// that the count of the missing functions sees it.
func TestCoverageFailsForAMissingFunction(t *testing.T) {
	funcs, err := fixture.Header(root(t))
	if err != nil {
		t.Fatal(err)
	}
	have := exportedFuncs(t)
	n := 0
	for _, f := range funcs {
		if f.Module != "heating" {
			continue
		}
		forms := []string{pascal(f.Name)}
		if f.HasBatch {
			forms = append(forms, pascal(f.Name)+"Batch")
		}
		if f.HasWith {
			forms = append(forms, pascal(f.Name)+"With")
		}
		if f.HasU {
			forms = append(forms, pascal(f.Name)+"U")
		}
		if f.HasPropagate {
			forms = append(forms, pascal(f.Name)+"Propagate")
		}
		for _, form := range forms {
			cut := map[string]bool{}
			for k := range have {
				if k != form {
					cut[k] = true
				}
			}
			got := missingByModule(funcs, cut)["heating"]
			if len(got) != 1 || got[0] != "heating."+form {
				t.Fatalf("removing %s gives %v", form, got)
			}
			n++
		}
	}
	if n < 20 {
		t.Fatalf("only %d forms of the heating module were checked", n)
	}
}
