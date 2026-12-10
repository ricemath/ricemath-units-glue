package unitsglue

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

// licenceNames lists the licence files that the module folder holds.
var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := os.ReadFile(filepath.Join(".", name))
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy is equal to the file in the repository root.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		root := repoFile(t, name)
		copied, err := os.ReadFile(filepath.Join(".", name))
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, copied) {
			t.Errorf("%s differs from the root file", name)
		}
	}
}
