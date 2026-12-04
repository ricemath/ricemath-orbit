/* Given the document, exported UDF results and registered ids must match it. */
/* Included by harness.c so the unchanged gate builds and lints this check. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
typedef XLOPER12 *(__stdcall *DocsUnary)(double);
typedef XLOPER12 *(__stdcall *DocsTernary)(double, double, double);
enum { docs_line_size = 2048, docs_example_count = 4 };

static int docs_scalar(char *line, size_t capacity, const char *formula,
                       const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) {
        (void)printf("XLL document example: %s did not return a number\n", formula);
        return 1;
    }
    const int length = snprintf(line, capacity, "%s = %.12g", formula, value->val.num);
    return length < 0 || (size_t)length >= capacity;
}

static int docs_example(HMODULE library, char lines[docs_example_count][docs_line_size]) {
    FARPROC address = GetProcAddress(library, "xll_true_from_eccentric");
    Udf anomaly = NULL;
    memcpy((void *)&anomaly, (const void *)&address, sizeof anomaly);
    address = GetProcAddress(library, "xll_stumpff_c2");
    DocsUnary stumpff = NULL;
    memcpy((void *)&stumpff, (const void *)&address, sizeof stumpff);
    address = GetProcAddress(library, "xll_combined_plane_change");
    DocsTernary maneuver = NULL;
    memcpy((void *)&maneuver, (const void *)&address, sizeof maneuver);
    if (anomaly == NULL || stumpff == NULL || maneuver == NULL) {
        (void)puts("XLL document example: missing export");
        return 1;
    }
    int failed = docs_scalar(lines[0], docs_line_size,
        "ORBIT.TRUE_FROM_ECCENTRIC(0.25,0.5)", anomaly(0.25, 0.5));
    failed |= docs_scalar(lines[1], docs_line_size,
        "ORBIT.STUMPFF_C2(1)", stumpff(1));
    failed |= docs_scalar(lines[2], docs_line_size,
        "ORBIT.COMBINED_PLANE_CHANGE(1,2,0.5)", maneuver(1, 2, 0.5));
    const XLOPER12 *error = anomaly(0.25, -1);
    if (error == NULL || error->xltype != xltypeErr || error->val.err != xlerrNum) {
        (void)puts("XLL document example: expected #NUM!");
        return 1;
    }
    (void)snprintf(lines[3], docs_line_size,
        "ORBIT.TRUE_FROM_ECCENTRIC(0.25,-1) = #NUM!");
    for (size_t i = 0; i < docs_example_count; ++i) { (void)puts(lines[i]); }
    return failed;
}

/* A missing, changed, truncated or extra output line reports its document line. */
static int docs_difference(size_t number, const char *expected, const char *actual) {
    (void)printf("docs/excel-xll.md:%zu: expected [%s], found [%s]\n",
                 number, expected, actual);
    return 1;
}

static int docs_read_line(FILE *document, char *line, size_t *number) {
    if (fgets(line, docs_line_size, document) == NULL) { return 0; }
    ++*number;
    const size_t end = strcspn(line, "\r\n");
    if (end == docs_line_size - 1) {
        (void)printf("docs/excel-xll.md:%zu: line too long\n", *number);
        return -1;
    }
    line[end] = '\0';
    return 1;
}

static int docs_output(FILE *document, char lines[docs_example_count][docs_line_size],
                       size_t *number) {
    char actual[docs_line_size] = {0};
    if (docs_read_line(document, actual, number) != 1 || strcmp(actual, "```text") != 0) {
        return docs_difference(*number, "```text", actual);
    }
    for (size_t i = 0; i < docs_example_count; ++i) {
        actual[0] = '\0';
        if (docs_read_line(document, actual, number) != 1 || strcmp(actual, lines[i]) != 0) {
            return docs_difference(*number, lines[i], actual);
        }
    }
    actual[0] = '\0';
    if (docs_read_line(document, actual, number) != 1 || strcmp(actual, "```") != 0) {
        return docs_difference(*number, "```", actual);
    }
    return 0;
}

static void docs_table_line(const char *line, unsigned *documented) {
    for (size_t i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
        char prefix[128];
        (void)snprintf(prefix, sizeof prefix, "| `%s` |", ids[i]);
        if (strncmp(line, prefix, strlen(prefix)) == 0) { ++documented[i]; }
    }
}

static void docs_policy_line(const char *line, const char *const *required,
                             unsigned *policy, size_t count) {
    for (size_t i = 0; i < count; ++i) {
        if (strstr(line, required[i]) != NULL) { policy[i] = 1; }
    }
}

/* Given the installation guide, it states the owner policy and declaration origin. */
static int docs_scan(FILE *document, char lines[docs_example_count][docs_line_size]) {
    static const char *const required[] = {
        "64-bit Excel for Windows only", "not signed", "not published",
        "Owner steps", "never signed (D55)", "Properties", "Unblock", "SmartScreen",
        "File > Options > Add-ins > Excel Add-ins > Browse",
        "public reference", "MIT OR Apache-2.0", "no Microsoft SDK file",
        "size checks", "no signing step", "certificate"
    };
    unsigned policy[sizeof required / sizeof required[0]] = {0};
    unsigned documented[sizeof ids / sizeof ids[0]] = {0};
    char line[docs_line_size];
    size_t number = 0;
    unsigned examples = 0;
    int read = 0;
    while ((read = docs_read_line(document, line, &number)) == 1) {
        docs_table_line(line, documented);
        docs_policy_line(line, required, policy, sizeof required / sizeof required[0]);
        if (strstr(line, "TODO") != NULL) {
            return docs_difference(number, "finished documentation", line);
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples;
            if (docs_output(document, lines, &number) != 0) { return 1; }
        }
    }
    if (read < 0 || ferror(document) != 0) { return 1; }
    if (examples != 1) { (void)puts("XLL document: expected one example marker"); return 1; }
    for (size_t i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
        if (documented[i] != 1) {
            (void)printf("XLL document: expected one function table row for %s\n", ids[i]);
            return 1;
        }
    }
    for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
        if (policy[i] == 0) {
            (void)printf("XLL document: missing installation/declaration text: %s\n", required[i]);
            return 1;
        }
    }
    return 0;
}

static int docs_check(HMODULE library) {
    char lines[docs_example_count][docs_line_size] = {{0}};
    if (docs_example(library, lines) != 0) { return 1; }
    FILE *document = fopen("docs/excel-xll.md", "r");
    if (document == NULL) { (void)puts("Cannot open docs/excel-xll.md"); return 1; }
    const int failed = docs_scan(document, lines);
    return fclose(document) != 0 || failed != 0;
}
