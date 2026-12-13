package sequences

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// docsRunDir writes a main package and a go.mod that points at this module, then runs it.
func docsRunDir(t *testing.T, source string) string {
	t.Helper()
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module example\n\ngo 1.24\n\nrequire ricemath.com/sequences v0.0.0\n\nre" + "place ricemath.com/sequences => " + root + "\n"
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOTOOLCHAIN=local")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

func TestDocsFunctionExamples(t *testing.T) {
	// Given each example block of go/README.md, when it runs, then its output equals the text block after it.
	readme := docsRead(t, "README.md")
	var snippets, wants []string
	var programs, programWants []string
	blocks := regexp.MustCompile("(?s)```(\\w*)\n(.*?)```").FindAllStringSubmatch(readme, -1)
	for i := 0; i+1 < len(blocks); i++ {
		if blocks[i][1] != "go" || blocks[i+1][1] != "text" {
			continue
		}
		if strings.HasPrefix(blocks[i][2], "package main") {
			programs = append(programs, blocks[i][2])
			programWants = append(programWants, blocks[i+1][2])
			continue
		}
		snippets = append(snippets, blocks[i][2])
		wants = append(wants, blocks[i+1][2])
	}
	if len(programs) != 2 {
		t.Fatalf("want 2 complete programs, got %d", len(programs))
	}
	if len(snippets) != 38 {
		t.Fatalf("want 38 function examples, got %d", len(snippets))
	}
	for i, p := range programs {
		if got := docsRunDir(t, p); got != programWants[i] {
			t.Errorf("complete program %d: want %q, got %q", i, programWants[i], got)
		}
	}
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math/big\"\n\n\tsequences \"ricemath.com/sequences\"\n)\n\n")
	src.WriteString("var (\n\t_ = errors.New\n\t_ = big.NewInt\n)\n\n")
	for i, s := range snippets {
		fmt.Fprintf(&src, "func ex%d() {\n", i)
		for _, line := range strings.Split(strings.TrimRight(s, "\n"), "\n") {
			src.WriteString("\t" + line + "\n")
		}
		src.WriteString("}\n\n")
	}
	src.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&src, "\tfmt.Println(\"== %d\")\n\tex%d()\n", i, i)
	}
	src.WriteString("}\n")
	parts := regexp.MustCompile(`(?m)^== \d+\n`).Split(docsRunDir(t, src.String()), -1)[1:]
	if len(parts) != len(wants) {
		t.Fatalf("want %d outputs, got %d", len(wants), len(parts))
	}
	for i := range wants {
		if parts[i] != wants[i] {
			t.Errorf("example %d: want %q, got %q", i, wants[i], parts[i])
		}
	}
}

func TestDocsReadmeHasASectionForEachFunction(t *testing.T) {
	// Given go/README.md, each function section has the labelled parts in order.
	readme := docsRead(t, "README.md")
	funcs := regexp.MustCompile("(?m)^### `(\\w+)`$").FindAllStringSubmatchIndex(readme, -1)
	if len(funcs) != 38 {
		t.Fatalf("want 38 function sections, got %d", len(funcs))
	}
	labels := []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"}
	for i, loc := range funcs {
		end := len(readme)
		if i+1 < len(funcs) {
			end = funcs[i+1][0]
		}
		body := readme[loc[0]:end]
		at := 0
		for _, label := range labels {
			j := strings.Index(body[at:], label)
			if j < 0 {
				t.Errorf("%s: label %s missing or out of order", readme[loc[2]:loc[3]], label)
				break
			}
			at += j
		}
	}
}
