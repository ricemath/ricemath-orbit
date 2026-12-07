// Package fixture reads the shared tab-separated oracle tables.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// Table holds the column names and unparsed row fields.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows with a different field count.
func Read(path string) (result *Table, err error) {
	file, err := os.OpenInRoot(filepath.Dir(path), filepath.Base(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	defer func() {
		if closeErr := file.Close(); closeErr != nil && err == nil {
			result, err = nil, fmt.Errorf("close fixture: %w", closeErr)
		}
	}()
	table := &Table{}
	scanner := bufio.NewScanner(file)
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture %s line %d: got %d fields, want %d", path, line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if scanErr := scanner.Err(); scanErr != nil {
		return nil, fmt.Errorf("scan fixture: %w", scanErr)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture %s: missing header", path)
	}
	return table, nil
}

// Col returns the column index, or -1 if name is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number; a dash denotes a missing value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture number %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		v, ok, err := Float(item)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture list %q: missing element", field)
		}
		values[i] = v
	}
	return values, nil
}
