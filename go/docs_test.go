// Documentation checks keep the public API and executable examples visible.
package sequences

import (
	"context"
	"fmt"
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatalf("read %s: %v", path, err)
	}
	return string(data)
}

func docsUnindent(text string) string {
	lines := strings.Split(strings.TrimSuffix(text, "\n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "\t")
	}
	return strings.Join(lines, "\n") + "\n"
}

func docsCompareOutput(want, got string) error {
	expected, actual := strings.Split(want, "\n"), strings.Split(got, "\n")
	for i := 0; i < max(len(expected), len(actual)); i++ {
		if i >= len(expected) || i >= len(actual) {
			return fmt.Errorf("example output line %d: line count differs", i+1)
		}
		if expected[i] != actual[i] {
			return fmt.Errorf("example output line %d: want %q, got %q", i+1, expected[i], actual[i])
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	// Given marked executable examples, their code and output must match the guide.
	guide := docsRead(t, repoPath(t, "docs/go.md"))
	source := docsRead(t, "example_test.go")
	parts := strings.Split(source, "\t// docs:start\n")
	if len(parts) != 3 {
		t.Fatalf("want two marked examples, got %d", len(parts)-1)
	}
	var output strings.Builder
	for _, part := range parts[1:] {
		code, tail, ok := strings.Cut(part, "\t// docs:end\n")
		if !ok || !strings.Contains(guide, "```go\n"+docsUnindent(code)+"```") {
			t.Fatal("marked example is missing from a go block in docs/go.md")
		}
		_, tail, ok = strings.Cut(tail, "\t// Output:\n")
		if !ok {
			t.Fatal("marked example has no Output block")
		}
		for _, line := range strings.Split(tail, "\n") {
			if !strings.HasPrefix(line, "\t//") {
				break
			}
			output.WriteString(strings.TrimPrefix(strings.TrimPrefix(line, "\t//"), " ") + "\n")
		}
	}
	_, block, ok := strings.Cut(guide, "<!-- expected output of go/example_test.go -->\n\n```text\n")
	if !ok {
		t.Fatal("missing expected output text block")
	}
	actual, _, closed := strings.Cut(block, "```")
	if !closed {
		t.Fatal("unclosed expected output text block")
	}
	if err := docsCompareOutput(output.String(), actual); err != nil {
		t.Fatal(err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	// Given the existing port coverage map, every mapped Go name must be documented.
	guide := docsRead(t, repoPath(t, "docs/go.md"))
	file, err := parser.ParseFile(token.NewFileSet(), "transform_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	ast.Inspect(file, func(node ast.Node) bool {
		function, ok := node.(*ast.FuncDecl)
		if !ok || function.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			return true
		}
		ast.Inspect(function.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			value := entry.Value
			if generic, isIndex := value.(*ast.IndexExpr); isIndex {
				value = generic.X
			}
			name, ok := value.(*ast.Ident)
			if !ok {
				t.Fatalf("unexpected port map value %T", value)
			}
			count++
			if !strings.Contains(guide, "`"+name.Name+"`") {
				t.Errorf("docs/go.md does not name %s", name.Name)
			}
			return false
		})
		return false
	})
	if count != 38 {
		t.Fatalf("want 38 documented ports, checked %d", count)
	}
}

func TestDocsGoOutputMismatchNamesTheLine(t *testing.T) {
	for _, pair := range [][2]string{{"totient: 1\n", "totient: 2\n"}, {"a\nb\n", "a\n"}} {
		if err := docsCompareOutput(pair[0], pair[1]); err == nil || !strings.Contains(err.Error(), "line") {
			t.Fatalf("want a line diagnostic for %q, got %v", pair, err)
		}
	}
}

func TestDocsGoSections(t *testing.T) {
	guide := docsRead(t, repoPath(t, "docs/go.md"))
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		if !strings.Contains(guide, "\n## "+section+"\n") {
			t.Errorf("missing section %s", section)
		}
	}
	if strings.Contains(guide, "TODO") {
		t.Error("unfinished documentation")
	}
}

// docsFirstExample returns the first marked example code and its output lines.
func docsFirstExample(t *testing.T) (code, output string) {
	t.Helper()
	source := docsRead(t, "example_test.go")
	parts := strings.Split(source, "\t// docs:start\n")
	if len(parts) < 2 {
		t.Fatal("no marked example")
	}
	code, tail, ok := strings.Cut(parts[1], "\t// docs:end\n")
	if !ok {
		t.Fatal("marked example has no end")
	}
	_, tail, ok = strings.Cut(tail, "\t// Output:\n")
	if !ok {
		t.Fatal("marked example has no Output block")
	}
	var out strings.Builder
	for _, line := range strings.Split(tail, "\n") {
		if !strings.HasPrefix(line, "\t//") {
			break
		}
		out.WriteString(strings.TrimPrefix(strings.TrimPrefix(line, "\t//"), " ") + "\n")
	}
	return docsUnindent(code), out.String()
}

// docsFence returns the body of the first fenced block with the given tag.
func docsFence(t *testing.T, text, tag string) string {
	t.Helper()
	_, rest, ok := strings.Cut(text, "```"+tag+"\n")
	if !ok {
		t.Fatalf("no %s block", tag)
	}
	body, _, ok := strings.Cut(rest, "```")
	if !ok {
		t.Fatalf("unclosed %s block", tag)
	}
	return body
}

func TestDocsReadmeSections(t *testing.T) {
	// Given go/README.md, its headings must be the required ones, in order.
	readme := docsRead(t, "README.md")
	want := []string{
		"# sequences", "## Install", "## Quick start", "## Functions", "## Errors",
		"## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
	}
	var got []string
	inFence := false
	for _, line := range strings.Split(readme, "\n") {
		if strings.HasPrefix(line, "```") {
			inFence = !inFence
		}
		if !inFence && (strings.HasPrefix(line, "# ") || strings.HasPrefix(line, "## ")) {
			got = append(got, line)
		}
	}
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Fatalf("README sections: want %q, got %q", want, got)
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sequences.svg)](https://pkg.go.dev/ricemath.com/sequences)"
	if !strings.Contains(readme, badge) {
		t.Error("README has no Go Reference badge")
	}
}

func TestDocsReadmeHoldsTheExample(t *testing.T) {
	// Given the first marked example, README.md must hold its code and its output.
	readme := docsRead(t, "README.md")
	code, output := docsFirstExample(t)
	block := docsFence(t, readme, "go")
	var body []string
	for _, line := range strings.Split(block, "\n") {
		if line == "package main" || line == "func main() {" {
			continue
		}
		body = append(body, strings.TrimPrefix(line, "\t"))
	}
	if !strings.Contains(strings.Join(body, "\n"), code) {
		t.Error("README go block does not hold the first marked example")
	}
	if err := docsCompareOutput(output, docsFence(t, readme, "text")); err != nil {
		t.Error(err)
	}
}

func TestDocsLinks(t *testing.T) {
	// Given the Markdown files of go/, each link is relative to a file or absolute https.
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := regexp.MustCompile("(?s)```.*?```|`[^`]*`").ReplaceAllString(docsRead(t, name), "")
		for _, match := range link.FindAllStringSubmatch(text, -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not allowed", name, target)
				continue
			}
			path, _, _ := strings.Cut(target, "#")
			if _, err := os.Stat(filepath.Clean(path)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestDocsChangelogTopVersion(t *testing.T) {
	// Given go/CHANGELOG.md, its top version equals Version and it names the tag form.
	text := docsRead(t, "CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(top) < 2 || top[1] != Version {
		t.Fatalf("top changelog version: want %s, got %v", Version, top)
	}
	if !strings.Contains(text, "`go/v<version>`") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
	if !strings.Contains(text, "First Go release") {
		t.Error("CHANGELOG.md has no first release line")
	}
}

func TestDocsNoReplaceLine(t *testing.T) {
	// Given the files of go/, none names a replace line or the old repository path.
	replace := regexp.MustCompile(`replace\s+ricemath\.com/sequences`)
	old := "github.com/ricemath/ricemath-sequences" + "-rust/go"
	root := os.DirFS(".")
	err := fs.WalkDir(root, ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || path == "docs_test.go" {
			return err
		}
		data, err := fs.ReadFile(root, path)
		if err != nil {
			return err
		}
		if replace.Match(data) || strings.Contains(string(data), old) {
			t.Errorf("%s names a replace line or the old path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

func TestDocsGoExamplesHaveCheckedOutput(t *testing.T) {
	file, err := parser.ParseFile(token.NewFileSet(), "example_test.go", nil, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	examples := doc.Examples(file)
	if len(examples) != 5 {
		t.Fatalf("want five checked examples, got %d", len(examples))
	}
	for _, example := range examples {
		if example.Output == "" {
			t.Errorf("Example%s has no checked output", example.Name)
		}
	}
}

func TestDocsReadmeExecutesEveryExample(t *testing.T) {
	// Given page examples, when compiled together, then every displayed output agrees.
	page := docsRead(t, "README.md")
	blocks := regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```").FindAllStringSubmatch(page, -1)
	if len(blocks) != 45 || strings.Count(page, "```go\n") != len(blocks) {
		t.Fatalf("want 45 checked examples, got %d", len(blocks))
	}
	var program strings.Builder
	program.WriteString("package main\nimport (\"fmt\"; \"math/big\"; \"ricemath.com/sequences\")\nfunc main() {\n")
	var expected strings.Builder
	for i, block := range blocks {
		code := block[1]
		if strings.HasPrefix(code, "package main") {
			if err := docsCompareOutput(block[2], docsRunProgram(t, code)); err != nil {
				t.Fatal(err)
			}
			continue
		}
		fmt.Fprintf(&program, "{\n%s\n}\nfmt.Println(\"example %d end\")\n", code, i)
		fmt.Fprintf(&expected, "%sexample %d end\n", block[2], i)
	}
	program.WriteString("}\n")
	if err := docsCompareOutput(expected.String(), docsRunProgram(t, program.String())); err != nil {
		t.Fatal(err)
	}
}

func docsRunProgram(t *testing.T, program string) string {
	t.Helper()
	source := filepath.Join(t.TempDir(), "main.go")
	if err := os.WriteFile(source, []byte(program), 0o600); err != nil {
		t.Fatal(err)
	}
	// The first go run of a cold build cache under -race (the gate) compiles the standard
	// library, which takes far longer than 15 s on a loaded machine. 2 minutes still fails a hang.
	ctx, cancel := context.WithTimeout(context.Background(), 2*time.Minute)
	defer cancel()
	command := exec.CommandContext(ctx, "go", "run")
	command.Args = append(command.Args, source)
	command.Env = append(os.Environ(), "GOPROXY=off", "GOMAXPROCS=2", "GOFLAGS=-p=2")
	output, err := command.CombinedOutput()
	if err != nil {
		t.Fatalf("page examples: %v\n%s", err, output)
	}
	return string(output)
}

func TestDocsReadmeFunctionSections(t *testing.T) {
	// Given the public port map, when the page is read, then every section has all fields.
	guide := docsRead(t, "README.md")
	sections := strings.Split(guide, "\n### `")
	count := 0
	for _, section := range sections[1:] {
		if !strings.Contains(section, "**Call:**") {
			continue
		}
		count++
		for _, label := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
			if !strings.Contains(section, "**"+label+":**") {
				t.Errorf("function %d lacks %s", count, label)
			}
		}
		if !strings.Contains(section, "| Name | Type | Unit | Meaning | Limits |") {
			t.Errorf("function %d lacks input table", count)
		}
	}
	if count != 43 {
		t.Fatalf("want 43 function sections, got %d", count)
	}
}
