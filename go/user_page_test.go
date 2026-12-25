package orbit

import (
	"context"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"
)

type pageExample struct {
	code, output string
	program      bool
}

func pageExamples(document string) ([]pageExample, error) {
	blocks := regexp.MustCompile("(?s)```go\\n(.*?)\\n```(.*?)```text\\n(.*?)\\n```").FindAllStringSubmatch(document, -1)
	if len(blocks) != strings.Count(document, "```go\n") || len(blocks) == 0 {
		return nil, fmt.Errorf("each Go example needs a text output block")
	}
	examples := make([]pageExample, 0, len(blocks))
	for _, block := range blocks {
		code := block[1]
		program := strings.HasPrefix(code, "package main\n")
		if program {
			_, body, found := strings.Cut(code, "func main() {\n")
			if !found || !strings.HasSuffix(body, "\n}") {
				return nil, fmt.Errorf("complete program needs func main")
			}
		}
		examples = append(examples, pageExample{code, block[3], program})
	}
	return examples, nil
}

// Given the page examples, when Go runs them, then every printed line matches the page.
func TestUserPageExamples(t *testing.T) {
	examples, err := pageExamples(readGoFolderFile(t, "README.md"))
	if err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 45*time.Second)
	defer cancel()
	var source, expected strings.Builder
	source.WriteString("package main\nimport (\"fmt\"; orbit \"ricemath.com/orbit\")\nfunc main() {\n")
	for _, example := range examples {
		if example.program {
			runPageProgram(ctx, t, example.code, example.output+"\n")
			continue
		}
		source.WriteString("{\n" + example.code + "\n}\n")
		expected.WriteString(example.output + "\n")
	}
	source.WriteString("}\n")
	runPageProgram(ctx, t, source.String(), expected.String())
}

func runPageProgram(ctx context.Context, t *testing.T, source, expected string) {
	t.Helper()
	path := filepath.Join(t.TempDir(), "main.go")
	if err := os.WriteFile(path, []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.CommandContext(ctx, "go", "run")
	cmd.Args = append(cmd.Args, path)
	cmd.Env = append(os.Environ(), "GOMAXPROCS=2", "GOPROXY=off", "GOSUMDB=off")
	output, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("page programs: %v\n%s", err, output)
	}
	if string(output) != expected {
		t.Fatalf("README.md output differs:\ngot:\n%s\nwant:\n%s", output, expected)
	}
}

// Given the public generic functions, when the page is checked, then each has a complete section.
func TestUserPageFunctionSections(t *testing.T) {
	document := readGoFolderFile(t, "README.md")
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, path := range files {
		if strings.HasSuffix(path, "_test.go") {
			continue
		}
		file, err := parser.ParseFile(token.NewFileSet(), path, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || (fn.Type.TypeParams == nil && fn.Name.Name != "TleChecksum" && fn.Name.Name != "ParseTle") || !fn.Name.IsExported() {
				continue
			}
			count++
			checkUserFunction(t, document, fn.Name.Name)
		}
	}
	if count != 154 {
		t.Fatalf("want 154 documented functions, got %d", count)
	}
}

func checkUserFunction(t *testing.T, document, name string) {
	t.Helper()
	_, body, found := strings.Cut(document, "### "+name+"\n")
	if !found {
		t.Errorf("README.md: missing section %s", name)
		return
	}
	body, _, _ = strings.Cut(body, "\n### ")
	for _, label := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
		if !strings.Contains(body, "**"+label+":**") {
			t.Errorf("%s: missing %s", name, label)
		}
	}
	if !strings.Contains(body, "| Name | Type | Unit | Meaning | Limits |") {
		t.Errorf("%s: missing input table", name)
	}
	if !strings.Contains(document, "["+name+"](#"+strings.ToLower(name)+")") {
		t.Errorf("%s: missing index link", name)
	}
}

// Given damaged example blocks, when parsed, then missing outputs and broken programs fail.
func TestUserPageExampleErrors(t *testing.T) {
	for _, document := range []string{"", "```go\nx()\n```", "```go\npackage main\nx()\n```\n```text\nx\n```"} {
		if _, err := pageExamples(document); err == nil {
			t.Errorf("accepted broken example %q", document)
		}
	}
}
