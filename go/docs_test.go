package orbit

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

func readGoDocument(t *testing.T) string {
	t.Helper()
	data := repoFile(t, "docs/go.md")
	return string(data)
}

// Given marked examples, when the guide is checked, then code and output match exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	document := readGoDocument(t)
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	set := token.NewFileSet()
	file, err := parser.ParseFile(set, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var outputs []string
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Body == nil {
			continue
		}
		body := string(source[set.Position(fn.Body.Lbrace).Offset+1 : set.Position(fn.Body.Rbrace).Offset])
		_, after, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		code, _, end := strings.Cut(after, "// docs:end")
		if !end {
			t.Fatalf("%s: missing docs:end", fn.Name.Name)
		}
		code = strings.TrimSpace(strings.ReplaceAll(code, "\n\t", "\n"))
		if !strings.Contains(document, "```go\n"+code+"\n```") {
			t.Errorf("%s: marked code missing from docs/go.md", fn.Name.Name)
		}
		_, output, found := strings.Cut(body, "// Output:\n")
		if !found {
			t.Fatalf("%s: missing Output block", fn.Name.Name)
		}
		for _, line := range strings.Split(strings.TrimSpace(output), "\n") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
		marked++
	}
	if marked != 2 {
		t.Fatalf("want 2 marked examples, got %d", marked)
	}
	_, after, found := strings.Cut(document, "<!-- expected output of go/example_test.go -->\n```text\n")
	actual, _, closed := strings.Cut(after, "\n```")
	if !found || !closed {
		t.Fatal("docs/go.md: missing expected output block")
	}
	compareGoDocOutput(t, strings.Join(outputs, "\n"), actual, strings.Count(document[:len(document)-len(after)], "\n")+1)
}

func compareGoDocOutput(t *testing.T, expected, actual string, firstLine int) {
	t.Helper()
	want, got := strings.Split(expected, "\n"), strings.Split(actual, "\n")
	for i, line := range want {
		if i >= len(got) {
			t.Fatalf("docs/go.md:%d: missing output line %q", firstLine+i, line)
		}
		if got[i] != line {
			t.Errorf("docs/go.md:%d: got %q, want %q", firstLine+i, got[i], line)
		}
	}
	if len(got) > len(want) {
		t.Errorf("docs/go.md:%d: unexpected output line %q", firstLine+len(want), got[len(want)])
	}
}

// Given the Rust-to-Go map, when the guide is checked, then every port is named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := readGoDocument(t)
	ports := rustGoPropagationPorts()
	if len(ports) != 55 {
		t.Fatalf("want 55 ports, got %d", len(ports))
	}
	for rustName, port := range ports {
		name := runtime.FuncForPC(reflect.ValueOf(port).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(document, "`"+name+"`") {
			t.Errorf("docs/go.md: missing %s (Rust %s)", name, rustName)
		}
	}
}

// markedExample returns the first docs:start code and its Output lines from example_test.go.
func markedExample(t *testing.T) (code string, output []string) {
	t.Helper()
	text := readGoFolderFile(t, "example_test.go")
	_, after, found := strings.Cut(text, "// docs:start\n")
	if !found {
		t.Fatal("example_test.go: no docs:start")
	}
	body, rest, found := strings.Cut(after, "// docs:end")
	if !found {
		t.Fatal("example_test.go: no docs:end")
	}
	code = strings.TrimSpace(strings.ReplaceAll(body, "\n\t", "\n"))
	_, rest, found = strings.Cut(rest, "// Output:\n")
	if !found {
		t.Fatal("example_test.go: no Output")
	}
	for _, line := range strings.Split(rest, "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "//") {
			break
		}
		output = append(output, strings.TrimSpace(strings.TrimPrefix(line, "//")))
	}
	return code, output
}

func readGoFolderFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given go/README.md, when it is read, then the sections come in the required order.
func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readGoFolderFile(t, "README.md")
	position := 0
	for _, heading := range []string{
		"# orbit, for Go\n", "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/orbit.svg)](https://pkg.go.dev/ricemath.com/orbit)",
		"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n", "\n## Number types\n", "\n## Accuracy\n",
		"\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n",
	} {
		index := strings.Index(readme[position:], heading)
		if index < 0 {
			t.Fatalf("README.md: missing or out of order: %q", strings.TrimSpace(heading))
		}
		position += index + len(heading)
	}
}

// Given go/README.md, when it is checked, then its example and output equal the first marked example.
func TestReadmeHoldsTheExample(t *testing.T) {
	readme := readGoFolderFile(t, "README.md")
	code, output := markedExample(t)
	_, after, found := strings.Cut(readme, "```go\n")
	block, _, closed := strings.Cut(after, "\n```")
	if !found || !closed {
		t.Fatal("README.md: missing go block")
	}
	var kept []string
	skip := true
	for _, line := range strings.Split(block, "\n") {
		if skip {
			if strings.HasPrefix(line, "func main() {") {
				skip = false
			}
			continue
		}
		if line == "}" {
			break
		}
		kept = append(kept, strings.TrimPrefix(line, "\t"))
	}
	if got := strings.Join(kept, "\n"); got != code {
		t.Errorf("README.md: go block body differs from example_test.go:\ngot  %q\nwant %q", got, code)
	}
	if !strings.Contains(block, "package main") {
		t.Error("README.md: go block has no package main")
	}
	_, after, found = strings.Cut(readme, "```text\n")
	text, _, closed := strings.Cut(after, "\n```")
	if !found || !closed {
		t.Fatal("README.md: missing text block")
	}
	lines := strings.Split(text, "\n")
	first := strings.Count(readme[:len(readme)-len(after)], "\n") + 1
	for i, want := range output {
		if i >= len(lines) {
			t.Fatalf("README.md:%d: missing output line %q", first+i, want)
		}
		if lines[i] != want {
			t.Errorf("README.md:%d: got %q, want %q", first+i, lines[i], want)
		}
	}
	if len(lines) > len(output) {
		t.Errorf("README.md:%d: unexpected output line %q", first+len(output), lines[len(output)])
	}
}

// Given the three guides, when links are checked, then each is relative to a file in go/ or is https.
func TestGuideLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		document := regexp.MustCompile("`[^`]*`").ReplaceAllString(readGoFolderFile(t, name), "")
		for _, match := range link.FindAllStringSubmatch(document, -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") || (name == "README.md" && strings.HasPrefix(target, "#")) {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "#") {
				t.Errorf("%s: bad link %q", name, target)
				continue
			}
			if _, err := os.Stat(strings.SplitN(target, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when read, then its top version equals Version and it names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	changelog := readGoFolderFile(t, "CHANGELOG.md")
	found := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if found == nil {
		t.Fatal("CHANGELOG.md: no version heading")
	}
	if found[1] != Version {
		t.Errorf("CHANGELOG.md: top version %q, want %q", found[1], Version)
	}
	if !strings.Contains(changelog, "go/v"+Version) {
		t.Errorf("CHANGELOG.md: missing tag go/v%s", Version)
	}
}

// Given the files in go/, when they are read, then none names a replace line for this module.
func TestNoReplaceLine(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		if entry.IsDir() || entry.Name() == "docs_test.go" {
			continue
		}
		text := readGoFolderFile(t, entry.Name())
		if strings.Contains(text, "github.com/ricemath/ricemath-orbit-rust/go") {
			t.Errorf("%s: names the old clone path", entry.Name())
		}
		for _, line := range strings.Split(text, "\n") {
			if strings.Contains(line, "replace") && strings.Contains(line, "ricemath.com/orbit") {
				t.Errorf("%s: replace line %q", entry.Name(), line)
			}
		}
	}
}
