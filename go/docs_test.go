package unitsglue

import (
	"fmt"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"path/filepath"
	"regexp"
	"os"
	"strings"
	"testing"
)

// Given the marked examples, when the document is checked, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	text := string(repoFile(t, "docs/go.md"))
	source := fixtureMust(os.ReadFile("example_test.go"))
	if err := checkGoExamples(text, source); err != nil {
		t.Fatal(err)
	}
	// Mutations exercise drift detection without changing the checked-in document.
	for _, tc := range []struct {
		name, old, replacement, diagnostic string
	}{
		{"product output", "SI pressure factor: 6894.757293", "changed", "output line 1"},
		{"error output", "NoValue: true", "NoValue: false", "output line 2"},
		{"missing output line", "NoValue: true\n", "", "output line 2"},
		{"extra output line", "NoValue: true\n", "NoValue: true\nextra\n", "output line 3"},
		{"product code", `FindUnit("lbf")`, `FindUnit("N")`, "Product: marked code differs"},
		{"error code", "Convert(1.7e308,", "Convert(1.0,", "_errors: marked code differs"},
		{"missing marker", "<!-- expected output of go/example_test.go -->", "", "missing expected output block"},
		{"unclosed output", "Reason: the result is not a finite normal value of the type\n```", "Reason: the result is not a finite normal value of the type\n", "unclosed expected output block"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			changed := strings.Replace(text, tc.old, tc.replacement, 1)
			check(t, changed != text, "mutation did not change the document")
			err := checkGoExamples(changed, source)
			check(t, err != nil && strings.Contains(err.Error(), tc.diagnostic), err)
		})
	}
}

func checkGoExamples(text string, source []byte) error {
	files := token.NewFileSet()
	file, err := parser.ParseFile(files, "example_test.go", source, parser.ParseComments)
	if err != nil {
		return fmt.Errorf("parse examples: %w", err)
	}
	var output strings.Builder
	marked := 0
	for _, example := range doc.Examples(file) {
		body := string(source[files.Position(example.Code.Pos()).Offset:files.Position(example.Code.End()).Offset])
		_, rest, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		code, _, ok := strings.Cut(rest, "// docs:end")
		if !ok {
			return fmt.Errorf("%s: missing docs:end", example.Name)
		}
		lines := strings.Split(strings.TrimRight(code, "\t\n"), "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, "\t")
		}
		if !strings.Contains(text, "```go\n"+strings.Join(lines, "\n")+"\n```") {
			return fmt.Errorf("%s: marked code differs from docs/go.md", example.Name)
		}
		output.WriteString(example.Output)
		marked++
	}
	if marked != 2 {
		return fmt.Errorf("want 2 marked examples, got %d", marked)
	}
	return checkGoOutput(text, output.String())
}

func checkGoOutput(text, expected string) error {
	marker := "<!-- expected output of go/example_test.go -->\n\n```text\n"
	_, rest, ok := strings.Cut(text, marker)
	if !ok {
		return fmt.Errorf("docs/go.md: missing expected output block")
	}
	actual, _, ok := strings.Cut(rest, "```")
	if !ok {
		return fmt.Errorf("docs/go.md: unclosed expected output block")
	}
	want, got := strings.Split(expected, "\n"), strings.Split(actual, "\n")
	for i := 0; i < max(len(want), len(got)); i++ {
		if i >= len(want) || i >= len(got) {
			return fmt.Errorf("docs/go.md: output line %d: line count differs", i+1)
		}
		if want[i] != got[i] {
			return fmt.Errorf("docs/go.md: output line %d: got %q, want %q", i+1, got[i], want[i])
		}
	}
	return nil
}

// Given the scalar port map, when the document is read, then every Go function is named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	text := string(repoFile(t, "docs/go.md"))
	for _, name := range []string{
		"Product", "Quotient", "Power", "Root", "FactorValue", "NewConversion",
		"Convert", "ConvertExact", "FormatBase", "SymbolOf", "FindUnit", "FindPrefix",
		"ParseUnit", "ConvertText", "Arguments", "FindArgument", "CheckArgument",
	} {
		if !strings.Contains(text, "`"+name+"`") {
			t.Errorf("docs/go.md: missing function %s", name)
		}
	}
}
