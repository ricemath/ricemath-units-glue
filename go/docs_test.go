package unitsglue

import (
	"fmt"
	"go/doc"
	"go/parser"
	"go/token"
	"os"
	"strings"
	"testing"
)

// Given the marked examples, when the document is checked, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	text := string(fixtureMust(os.ReadFile("../docs/go.md")))
	source := fixtureMust(os.ReadFile("example_test.go"))
	if err := checkGoExamples(text, source); err != nil {
		t.Fatal(err)
	}
	t.Run("changed output names its line", func(t *testing.T) {
		marker := "<!-- expected output of go/example_test.go -->\n\n```text\n"
		before, after, ok := strings.Cut(text, marker)
		check(t, ok, "missing output marker")
		changed := before + marker + "changed\n" + strings.SplitN(after, "\n", 2)[1]
		err := checkGoExamples(changed, source)
		check(t, err != nil && strings.Contains(err.Error(), "output line 1"), err)
	})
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
	text := string(fixtureMust(os.ReadFile("../docs/go.md")))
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
