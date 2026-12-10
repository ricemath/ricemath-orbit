package orbit

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"reflect"
	"runtime"
	"strings"
	"testing"
)

func readGoDocument(t *testing.T) string {
	t.Helper()
	data, err := repoFile(t, "docs/go.md"), error(nil)
	if err != nil {
		t.Fatal(err)
	}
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
