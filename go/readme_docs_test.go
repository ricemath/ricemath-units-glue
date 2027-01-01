package unitsglue

import (
	"fmt"
	"os"
	"os/exec"
	"regexp"
	"strings"
	"testing"
)

// Given go/README.md, when the headings are read, then the sections stay in the planned order.
func TestReadmeSectionsAreInOrder(t *testing.T) {
	text := "\n" + string(fixtureMust(os.ReadFile("README.md")))
	pos := 0
	for _, h := range []string{
		"# unitsglue, for Go", "## Install", "## Quick start", "## Functions", "## Errors",
		"## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
	} {
		i := strings.Index(text[pos:], "\n"+h+"\n")
		if i < 0 {
			t.Fatalf("README.md: section %q missing or out of order", h)
		}
		pos += i + 1 + len(h)
	}
}

// Given each function of the scalar API, when go/README.md is read, then it has a full section for it.
func TestReadmeHasASectionForEveryFunction(t *testing.T) {
	text := string(fixtureMust(os.ReadFile("README.md")))
	for _, name := range []string{
		"Product", "Quotient", "Power", "Root", "FactorValue", "NewConversion",
		"Convert", "ConvertExact", "FormatBase", "SymbolOf", "FindUnit", "FindPrefix",
		"ParseUnit", "ConvertText", "Arguments", "FindArgument", "CheckArgument", "ConvertTable",
	} {
		_, rest, ok := strings.Cut(text, "\n### `"+name+"`\n")
		if !ok {
			t.Errorf("README.md: no section for %s", name)
			continue
		}
		section, _, _ := strings.Cut(rest, "\n### ")
		for _, label := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(section, label) {
				t.Errorf("README.md: %s has no %s", name, label)
			}
		}
	}
}

// Given the Example blocks of go/README.md, when each runs, then its printed output equals the block after it.
func TestReadmeFunctionExamplesRun(t *testing.T) {
	text := string(fixtureMust(os.ReadFile("README.md")))
	pattern := regexp.MustCompile("(?s)### `(\\w+)`\n.*?\\*\\*Example:\\*\\*\n\n```go\n(.*?)```\n\n```text\n(.*?)```")
	found := pattern.FindAllStringSubmatch(text, -1)
	check(t, len(found) == 18, "want 18 function examples")
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math/big\"\n\n\tunitsglue \"ricemath.com/units-glue\"\n)\n\nvar _ = errors.Is\nvar _ = big.NewInt\n\n")
	for i, m := range found {
		fmt.Fprintf(&src, "func f%d() {\n%s}\n\n", i, m[2])
	}
	src.WriteString("func main() {\n")
	for i := range found {
		fmt.Fprintf(&src, "\tfmt.Println(\"@@%d\")\n\tf%d()\n", i, i)
	}
	src.WriteString("}\n")
	dir := t.TempDir()
	wd := fixtureMust(os.Getwd())
	mod := "module x\n\ngo 1.24\n\nrequire ricemath.com/units-glue v0.0.0\n\nreplace ricemath.com/units-glue => " + wd + "\n"
	check(t, os.WriteFile(dir+"/go.mod", []byte(mod), 0o600) == nil, "write go.mod")
	check(t, os.WriteFile(dir+"/main.go", []byte(src.String()), 0o600) == nil, "write main.go")
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	out, err := cmd.CombinedOutput()
	check(t, err == nil, string(out))
	parts := regexp.MustCompile(`(?m)^@@\d+\n`).Split(string(out), -1)[1:]
	check(t, len(parts) == len(found), "output blocks differ from example blocks")
	for i, m := range found {
		if parts[i] != m[3] {
			t.Errorf("README.md: example of %s printed %q, page shows %q", m[1], parts[i], m[3])
		}
	}
}
