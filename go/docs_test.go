package unitsglue

import (
	"fmt"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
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

var readmeSections = []string{
	"# unitsglue, for Go", "## Install", "## Quick start", "## Functions", "## Errors",
	"## Accuracy", "## Release notes", "## Help",
}

// Given go/README.md, when the headings are read, then the sections are in order.
func TestReadmeHasSectionsInOrder(t *testing.T) {
	text := "\n" + string(fixtureMust(os.ReadFile("README.md")))
	pos := 0
	for _, h := range readmeSections {
		i := strings.Index(text[pos:], "\n"+h+"\n")
		if i < 0 {
			t.Fatalf("README.md: section %q missing or out of order", h)
		}
		pos += i + 1 + len(h)
	}
}

func readmeBlock(text, fence string) (string, bool) {
	_, rest, ok := strings.Cut(text, "```"+fence+"\n")
	if !ok {
		return "", false
	}
	block, _, ok := strings.Cut(rest, "```")
	return block, ok
}

func readmeExampleErr(text string, source []byte) error {
	files := token.NewFileSet()
	file, err := parser.ParseFile(files, "example_test.go", source, parser.ParseComments)
	if err != nil {
		return err
	}
	var code, output string
	for _, example := range doc.Examples(file) {
		body := string(source[files.Position(example.Code.Pos()).Offset:files.Position(example.Code.End()).Offset])
		_, rest, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		part, _, _ := strings.Cut(rest, "// docs:end")
		code, output = part, example.Output
		break
	}
	if code == "" {
		return fmt.Errorf("no marked example")
	}
	_, text, _ = strings.Cut(text, "\n## Quick start\n")
	block, ok := readmeBlock(text, "go")
	if !ok {
		return fmt.Errorf("README.md: no go block")
	}
	_, body, ok := strings.Cut(block, "func main() {\n")
	if !ok {
		return fmt.Errorf("README.md: no func main")
	}
	body = strings.TrimSuffix(strings.TrimRight(body, "\n"), "}")
	norm := func(s string) string {
		lines := strings.Split(strings.TrimSpace(s), "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, "\t")
		}
		return strings.Join(lines, "\n")
	}
	if norm(body) != norm(code) {
		return fmt.Errorf("README.md: go block differs from the marked example")
	}
	got, ok := readmeBlock(text, "text")
	if !ok {
		return fmt.Errorf("README.md: no text block")
	}
	want, have := strings.Split(output, "\n"), strings.Split(got, "\n")
	for i := 0; i < max(len(want), len(have)); i++ {
		if i >= len(want) || i >= len(have) {
			return fmt.Errorf("README.md: output line %d: line count differs", i+1)
		}
		if want[i] != have[i] {
			return fmt.Errorf("README.md: output line %d: got %q, want %q", i+1, have[i], want[i])
		}
	}
	return nil
}

// Given go/README.md, when the example is compared, then code and output match, and a changed output fails with its line.
func TestReadmeHoldsTheExample(t *testing.T) {
	text := string(fixtureMust(os.ReadFile("README.md")))
	source := fixtureMust(os.ReadFile("example_test.go"))
	if err := readmeExampleErr(text, source); err != nil {
		t.Fatal(err)
	}
	changed := strings.Replace(text, "SI pressure factor: 6894.757293", "changed", 1)
	check(t, changed != text, "mutation did not change the document")
	err := readmeExampleErr(changed, source)
	check(t, err != nil && strings.Contains(err.Error(), "output line 1"), err)
}

var codeSpans = regexp.MustCompile("(?s)```.*?```|`[^`\n]*`")

// stripCode removes code blocks and code spans, which can hold text that looks like a link.
func stripCode(text string) string { return codeSpans.ReplaceAllString(text, "") }

var markdownLink = regexp.MustCompile(`\]\(([^)]*)\)`)

// Given the go/ documents, when links are read, then each is https or a relative existing file.
func TestGoDocumentLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := stripCode(string(fixtureMust(fs.ReadFile(os.DirFS("."), name))))
		for _, m := range markdownLink.FindAllStringSubmatch(text, -1) {
			link, _, _ := strings.Cut(m[1], "#")
			if strings.HasPrefix(link, "https://") || (link == "" && strings.HasPrefix(m[1], "#")) {
				continue
			}
			if link == "" || strings.Contains(link, "://") || strings.HasPrefix(link, "/") {
				t.Errorf("%s: bad link %q", name, m[1])
				continue
			}
			if _, err := fs.Stat(os.DirFS("."), link); err != nil {
				t.Errorf("%s: link %q: no such file", name, m[1])
			}
		}
	}
}

// Given go/CHANGELOG.md, when the top entry is read, then it equals Version and names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	text := string(fixtureMust(os.ReadFile("CHANGELOG.md")))
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	check(t, len(m) > 1 && m[1] == Version, "top version differs from Version")
	check(t, strings.Contains(text, "go/v<version>"), "CHANGELOG.md: tag form missing")
}

// Given the files in go/, when they are read, then none names a replace line or the old path.
func TestNoReplaceLine(t *testing.T) {
	old := "github.com/ricemath/ricemath-units-glue-rust" + "/go"
	err := fs.WalkDir(os.DirFS("."), ".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		if strings.HasSuffix(path, "docs_test.go") || strings.Contains(path, "testdata") || strings.Contains(path, "worker-notes") {
			return nil
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		text := string(data)
		if strings.Contains(text, old) || strings.Contains(text, "replace ricemath.com/units-glue") {
			t.Errorf("%s: names a replace line or the old path", path)
		}
		return nil
	})
	check(t, err == nil, err)
}
