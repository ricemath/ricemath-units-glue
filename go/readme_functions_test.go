package unitsglue

import (
	"fmt"
	"math/big"
	"os"
	"regexp"
	"strings"
	"testing"
)

// readmeMust returns the value of a call that cannot fail for the documented inputs.
func readmeMust[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

// readmeReplays holds one replay for each example block of go/README.md. A replay makes the
// same calls as its example block and returns the text that the block prints.
var readmeReplays = map[string]func() string{
	"Product": func() string {
		lbf, ft := readmeMust(FindUnit("lbf")), readmeMust(FindUnit("ft"))
		work := readmeMust(Product(&lbf, &ft))
		return fmt.Sprintf("%.10g\n", work.Value())
	},
	"Quotient": func() string {
		m, s := readmeMust(FindUnit("m")), readmeMust(FindUnit("s"))
		speed := readmeMust(Quotient(&m, &s))
		return fmt.Sprintln(speed.Dimension().Exponents)
	},
	"Power": func() string {
		ft := readmeMust(FindUnit("ft"))
		area := readmeMust(Power(&ft, 2))
		return fmt.Sprintf("%.8g\n", area.Value())
	},
	"Root": func() string {
		ft := readmeMust(FindUnit("ft"))
		area := readmeMust(Power(&ft, 2))
		side := readmeMust(Root(&area, 2))
		return fmt.Sprintf("%.8g\n", side.Value())
	},
	"FactorValue": func() string {
		in := readmeMust(FindUnit("in"))
		wide := readmeMust(FactorValue[float64](&in))
		narrow := readmeMust(FactorValue[float32](&in))
		return fmt.Sprintf("%.10g %.10g\n", wide, narrow)
	},
	"NewConversion": func() string {
		degF, degC := readmeMust(FindUnit("degF")), readmeMust(FindUnit("degC"))
		c := readmeMust(NewConversion(&degF, &degC))
		return fmt.Sprintf("ratio %s, zero %s\n", c.Ratio(), c.Zero())
	},
	"FindUnit": func() string {
		km := readmeMust(FindUnit("km"))
		return fmt.Sprintf("%.10g\n", km.Value())
	},
	"FindPrefix": func() string {
		p := readmeMust(FindPrefix("k"))
		return fmt.Sprintf("%s %d\n", p.Name, p.Exponent)
	},
	"Convert": func() string {
		psi, pa := readmeMust(FindUnit("psi")), readmeMust(FindUnit("Pa"))
		return fmt.Sprintf("%.10g\n", readmeMust(Convert(30.0, &psi, &pa)))
	},
	"ConvertExact": func() string {
		ft, m := readmeMust(FindUnit("ft")), readmeMust(FindUnit("m"))
		three := readmeMust(RationalFromInt(big.NewInt(3)))
		return fmt.Sprintln(readmeMust(ConvertExact(three, &ft, &m)))
	},
	"FormatBase": func() string {
		pressure := readmeMust(ParseUnit("Pa"))
		buf := make([]uint8, 32)
		return fmt.Sprintln(readmeMust(FormatBase(pressure.Dimension(), buf)))
	},
	"SymbolOf": func() string {
		l := readmeMust(FindUnit("L"))
		return fmt.Sprintln(readmeMust(SymbolOf(&l)))
	},
	"ParseUnit": func() string {
		u := readmeMust(ParseUnit("lbf/in^2"))
		return fmt.Sprintf("%v %.10g\n", u.Dimension().Exponents, u.Value())
	},
	"ConvertText": func() string {
		return fmt.Sprintln(readmeMust(ConvertText(100.0, "degC", "degF")))
	},
	"Arguments": func() string {
		list := readmeMust(Arguments("ricemath-psychro", "calc_from_rel_hum", "si"))
		var out strings.Builder
		for _, a := range list {
			fmt.Fprintf(&out, "%s %s %s\n", a.Role, a.Name, a.Stated)
		}
		return out.String()
	},
	"FindArgument": func() string {
		a := readmeMust(FindArgument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb"))
		return fmt.Sprintf("%s %s\n", a.Name, a.Stated)
	},
	"CheckArgument": func() string {
		a := readmeMust(FindArgument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb"))
		degF := readmeMust(FindUnit("degF"))
		c := readmeMust(CheckArgument(a, &degF))
		return fmt.Sprintf("ratio %s, zero %s\n", c.Ratio(), c.Zero())
	},
}

var sectionStart = regexp.MustCompile("(?m)^### `([A-Za-z]+)`")

// Given go/README.md, when each function section is read, then its example block calls the function and the output block equals the replay.
func TestReadmeFunctionExamples(t *testing.T) {
	text := string(fixtureMust(os.ReadFile("README.md")))
	found := map[string]bool{}
	starts := sectionStart.FindAllStringSubmatchIndex(text, -1)
	for i, at := range starts {
		name := text[at[2]:at[3]]
		end := len(text)
		if i+1 < len(starts) {
			end = starts[i+1][0]
		}
		if cut := strings.Index(text[at[0]:end], "\n## "); cut >= 0 {
			end = at[0] + cut
		}
		body := text[at[0]:end]
		found[name] = true
		replay, ok := readmeReplays[name]
		if !ok {
			t.Errorf("README.md: section %s has no replay", name)
			continue
		}
		for _, label := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(body, "- "+label) {
				t.Errorf("README.md: section %s has no %s", name, label)
			}
		}
		_, after, _ := strings.Cut(body, "- **Example:**")
		_, rest, ok := strings.Cut(after, "```go\n")
		block, rest, ok2 := strings.Cut(rest, "```\n")
		if !ok || !ok2 || !strings.Contains(block, "unitsglue."+name) {
			t.Errorf("README.md: section %s has no go example that calls it", name)
			continue
		}
		_, want, ok := strings.Cut(rest, "```text\n")
		want, _, ok2 = strings.Cut(want, "```")
		if !ok || !ok2 {
			t.Errorf("README.md: section %s has no output block", name)
			continue
		}
		want = strings.TrimPrefix(strings.ReplaceAll(strings.TrimRight(want, " "), "\n  ", "\n"), "  ")
		if got := replay(); got != want {
			t.Errorf("README.md: section %s: output %q, replay %q", name, want, got)
		}
	}
	for name := range readmeReplays {
		if !found[name] {
			t.Errorf("README.md: no section for %s", name)
		}
	}
}

// Given go/README.md, when the Functions table is read, then each section name has a link in the index.
func TestReadmeIndexLinksSections(t *testing.T) {
	text := string(fixtureMust(os.ReadFile("README.md")))
	for name := range readmeReplays {
		if !strings.Contains(text, "[`"+name+"`](#"+strings.ToLower(name)+")") {
			t.Errorf("README.md: no index link for %s", name)
		}
	}
}
