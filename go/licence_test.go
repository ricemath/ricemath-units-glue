package unitsglue

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

// licenseNames lists the license files that the module folder holds.
var licenseNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each license file is in the module folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenseNames {
		data, err := fs.ReadFile(os.DirFS("."), name)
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
	for _, name := range licenseNames {
		root := repoFile(t, name)
		copied, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, copied) {
			t.Errorf("%s differs from the root file", name)
		}
	}
}
