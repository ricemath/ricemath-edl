package edl

import (
	"bytes"
	"os"
	"testing"
)

// The NOTICE of the Go module is a copy of the root NOTICE: the module ships without the root folder.
func TestNoticeCopyEqualsRoot(t *testing.T) {
	root, err := os.ReadFile("../NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	copy, err := os.ReadFile("NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(root, copy) {
		t.Fatal("go/NOTICE differs from NOTICE; copy the root file over it")
	}
}
