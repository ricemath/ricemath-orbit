//go:build cgo && ricemath_capi

package orbitcgo

import (
	"os"
	"path/filepath"
	"testing"
)

// repoPath returns the path of rel from the repository root (two levels above this folder).
// A missing path fails when RICEMATH_REPO_TESTS is 1, else it skips the test.
func repoPath(t testing.TB, rel string) string {
	t.Helper()
	path := filepath.Join("..", "..", filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found: %v", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}
