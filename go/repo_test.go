package unitsglue

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot is the parent folder of go/: the clone of the repository, when there is one.
func repoRoot() string {
	dir, err := filepath.Abs("..")
	if err != nil {
		return ""
	}
	return dir
}

// missing fails the test in the repository gate and skips it in a copy of go/ alone.
func missing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file; rel is a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(), filepath.FromSlash(rel)))
	if err != nil {
		missing(t, rel)
	}
	return data
}

// repoDir opens a folder; rel is a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		missing(t, rel)
	}
	return os.DirFS(path)
}

// TestFixtureCopies checks that go/testdata/fixtures holds the same bytes as tests/fixtures.
func TestFixtureCopies(t *testing.T) {
	dir := repoDir(t, "tests/fixtures")
	entries, err := os.ReadDir("testdata/fixtures")
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range entries {
		original, err := fs.ReadFile(dir, e.Name())
		if err != nil {
			t.Fatal(err)
		}
		copied, err := os.ReadFile(filepath.Join("testdata", "fixtures", e.Name()))
		if err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(original, copied) {
			t.Errorf("%s differs from tests/fixtures/%s", e.Name(), e.Name())
		}
	}
}
