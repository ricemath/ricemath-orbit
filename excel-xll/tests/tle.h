/* Given the reference rows of tests/data/tle.tsv, ORBIT.TLE_CHECKSUM and ORBIT.PARSE_TLE match them at the Rust test tolerance, and a bad line gives #NUM!. */
typedef XLOPER12 *(__stdcall *TleOne)(XLOPER12 *);
typedef XLOPER12 *(__stdcall *TleTwo)(XLOPER12 *, XLOPER12 *);
static XLOPER12 tle_text(const char *text, XCHAR buffer[256]) {
    const size_t length = strlen(text);
    for (size_t i = 0; i < length && i < 255; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)length;
    return (XLOPER12){.val.str = buffer, .xltype = xltypeStr};
}
static int tle_near(double got, double want) {
    const double difference = got > want ? got - want : want - got;
    const double size = want < 0 ? -want : want;
    return difference <= 2.3e-16 * size;
}
static int tle_parse_row(TleTwo parse, char *const *f, unsigned *ok, unsigned *bad) {
    XCHAR b1[256] = {0}; XCHAR b2[256] = {0}; XLOPER12 l1 = tle_text(f[2], b1); XLOPER12 l2 = tle_text(f[3], b2);
    const XLOPER12 *got = parse(&l1, &l2);
    if (got == NULL) { return 0; }
    if (strcmp(f[1], "-") != 0) { ++*bad; return got->xltype == xltypeErr && got->val.err == xlerrNum; }
    if (got->xltype != xltypeMulti || got->val.array.columns != 17 || got->val.array.rows != 1) { return 0; }
    const XLOPER12 *c = got->val.array.lparray;
    double want[14] = {0};
    for (size_t i = 0; i < 14; ++i) { want[i] = strtod(f[4 + i], NULL); }
    /* cell order: satnum, class, designator, epoch_year, epoch_day, ndot, nddot, bstar, ephemeris, element_number, incl, raan, ecc, argp, mean_anomaly, mean_motion, rev */
    int good = c[0].val.num == want[0] && c[3].val.num == want[1] && c[16].val.num == want[12] && c[9].val.num == want[13];
    good = good && c[1].xltype == xltypeStr && c[1].val.str[0] == 1 && c[2].xltype == xltypeStr && c[8].val.num == 0;
    const size_t at[10] = {4, 5, 6, 7, 12, 10, 11, 13, 14, 15};
    for (size_t i = 0; i < 10; ++i) { good = good && tle_near(c[at[i]].val.num, want[2 + i]); }
    ++*ok; return good;
}
static int tle_row(TleOne sum, TleTwo parse, char *line, unsigned *ok, unsigned *bad, unsigned *sums) {
    char *f[18] = {0}; size_t n = 0;
    for (char *p = line; n < 18; ++n) { f[n] = p; char *tab = strchr(p, '\t'); if (tab == NULL) { ++n; break; } *tab = '\0'; p = tab + 1; }
    if (n == 0 || n > 18) { return 0; }
    size_t last = n - 1; size_t cut = strcspn(f[last], "\r\n");
    if (cut >= strlen(f[last]) + 1) { return 0; }
    char *end = f[last] + cut; *end = '\0';
    if (strcmp(f[0], "tle_checksum") == 0 && n == 4) {
        XCHAR buffer[256] = {0}; XLOPER12 text = tle_text(f[2], buffer); const XLOPER12 *got = sum(&text); ++*sums;
        return got != NULL && got->xltype == xltypeNum && got->val.num == strtod(f[3], NULL);
    }
    return strcmp(f[0], "parse_tle") == 0 && n == 18 && tle_parse_row(parse, f, ok, bad);
}
static int tle_check(HMODULE library, const char *path) {
    FARPROC address = GetProcAddress(library, "xll_tle_checksum"); TleOne sum = NULL; memcpy((void *)&sum, (const void *)&address, sizeof sum);
    address = GetProcAddress(library, "xll_parse_tle"); TleTwo parse = NULL; memcpy((void *)&parse, (const void *)&address, sizeof parse);
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)puts("XLL TLE: missing data"); return 1; }
    if (sum == NULL || parse == NULL) { (void)fclose(file); (void)puts("XLL TLE: missing export"); return 1; }
    char line[1024]; unsigned ok = 0; unsigned bad = 0; unsigned sums = 0; unsigned differences = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#') { continue; }
        if (!tle_row(sum, parse, line, &ok, &bad, &sums)) { ++differences; }
    }
    (void)fclose(file);
    /* Given a number where text is needed, the result is #VALUE!. */
    XLOPER12 number = {.val.num = 1, .xltype = xltypeNum};
    const XLOPER12 *got = sum(&number);
    if (got == NULL || got->xltype != xltypeErr || got->val.err != xlerrValue) { ++differences; }
    (void)printf("XLL TLE: %u parsed, %u rejected, %u checksums, %u differences\n", ok, bad, sums, differences);
    return ok == 80 && bad == 26 && sums == 40 && differences == 0 ? 0 : 1;
}
