/* Hand-written MEX commands for the text and record functions: tle_checksum, parse_tle, sgp4_init. */
#define TLE_LINE_MAX 1024
static char *text_argument(const mxArray *value, const char *what) {
    if (!mxIsChar(value) || mxGetM(value) > 1) { invalid(what); }
    char *text = mxArrayToString(value);
    if (text == NULL || strlen(text) >= TLE_LINE_MAX) { invalid("text is too long"); }
    return text;
}
static double scalar_field(const mxArray *record, const char *name) {
    const mxArray *value = mxGetField(record, 0, name);
    if (value == NULL || !mxIsNumeric(value) || mxIsComplex(value) || mxGetNumberOfElements(value) != 1) {
        invalid("tle field must be a real numeric scalar");
    }
    return mxGetScalar(value);
}
static void text_field(const mxArray *record, const char *name, uint8_t *target, size_t size) {
    const mxArray *value = mxGetField(record, 0, name);
    if (value == NULL || !mxIsChar(value) || mxGetNumberOfElements(value) > size) {
        invalid("tle text field must be a char row that fits the field");
    }
    char buffer[16] = {0};
    mxGetString(value, buffer, sizeof(buffer));
    memset(target, ' ', size);
    memcpy(target, buffer, strlen(buffer));
}
static void tle_from_record(const mxArray *record, rm_orbit_tle *tle) {
    if (!mxIsStruct(record) || mxGetNumberOfElements(record) != 1) { invalid("expected scalar struct"); }
    memset(tle, 0, sizeof(*tle));
    tle->satnum = (uint32_t)integer_value(scalar_field(record, "satnum"), 1);
    uint8_t classification[1];
    text_field(record, "classification", classification, 1);
    tle->classification = classification[0];
    text_field(record, "designator", tle->designator, sizeof(tle->designator));
    tle->epoch_year = (uint32_t)integer_value(scalar_field(record, "epoch_year"), 1);
    tle->epoch_day = scalar_field(record, "epoch_day");
    tle->ndot = scalar_field(record, "ndot");
    tle->nddot = scalar_field(record, "nddot");
    tle->bstar = scalar_field(record, "bstar");
    tle->ephemeris_type = (uint8_t)integer_value(scalar_field(record, "ephemeris_type"), 1);
    tle->element_number = (uint32_t)integer_value(scalar_field(record, "element_number"), 1);
    tle->inclination = scalar_field(record, "inclination");
    tle->raan = scalar_field(record, "raan");
    tle->eccentricity = scalar_field(record, "eccentricity");
    tle->arg_perigee = scalar_field(record, "arg_perigee");
    tle->mean_anomaly = scalar_field(record, "mean_anomaly");
    tle->mean_motion = scalar_field(record, "mean_motion");
    tle->rev_number = (uint32_t)integer_value(scalar_field(record, "rev_number"), 1);
}
static mxArray *record_from_tle(const rm_orbit_tle *tle) {
    mxArray *record = mxCreateStructMatrix(1, 1, 0, NULL);
    const char one[2] = {(char)tle->classification, '\0'};
    char design[9] = {0};
    memcpy(design, tle->designator, 8);
    set_number(record, "satnum", (double)tle->satnum);
    set_text(record, "classification", one);
    set_text(record, "designator", design);
    set_number(record, "epoch_year", (double)tle->epoch_year);
    set_number(record, "epoch_day", tle->epoch_day);
    set_number(record, "ndot", tle->ndot);
    set_number(record, "nddot", tle->nddot);
    set_number(record, "bstar", tle->bstar);
    set_number(record, "ephemeris_type", (double)tle->ephemeris_type);
    set_number(record, "element_number", (double)tle->element_number);
    set_number(record, "inclination", tle->inclination);
    set_number(record, "raan", tle->raan);
    set_number(record, "eccentricity", tle->eccentricity);
    set_number(record, "arg_perigee", tle->arg_perigee);
    set_number(record, "mean_anomaly", tle->mean_anomaly);
    set_number(record, "mean_motion", tle->mean_motion);
    set_number(record, "rev_number", (double)tle->rev_number);
    return record;
}
/* Returns NULL when the name is not one of the three commands. */
static mxArray *tle_command(const char *name, int count, const mxArray *const *args, mxArray **error) {
    rm_orbit_error_detail detail = {0};
    int32_t status = 0;
    mxArray *result = NULL;
    if (strcmp(name, "tle_checksum") == 0) {
        if (count != 1) { invalid("wrong argument count"); }
        const char *line = text_argument(args[0], "expected a char row");
        uint8_t sum = 0;
        status = rm_orbit_tle_checksum(line, strlen(line), &sum, &detail);
        if (status == 0) { result = mxCreateDoubleScalar((double)sum); }
    } else if (strcmp(name, "parse_tle") == 0) {
        if (count != 2) { invalid("wrong argument count"); }
        const char *line1 = text_argument(args[0], "expected a char row");
        const char *line2 = text_argument(args[1], "expected a char row");
        rm_orbit_tle tle;
        status = rm_orbit_parse_tle(line1, strlen(line1), line2, strlen(line2), &tle, &detail);
        if (status == 0) { result = record_from_tle(&tle); }
    } else if (strcmp(name, "sgp4_init") == 0) {
        if (count != 2) { invalid("wrong argument count"); }
        rm_orbit_tle tle;
        tle_from_record(args[0], &tle);
        if (!mxIsNumeric(args[1]) || mxGetNumberOfElements(args[1]) != 1) { invalid("gravity must be a scalar"); }
        int32_t gravity = (int32_t)integer_value(mxGetScalar(args[1]), 0);
        rm_orbit_sgp4 model;
        status = rm_orbit_sgp4_init(&tle, gravity, &model, &detail);
        if (status == 0) {
            mxArray *words = mxCreateNumericMatrix(1, 64, mxUINT64_CLASS, mxREAL);
            memcpy(mxGetData(words), model.words, sizeof(model.words));
            result = mxCreateStructMatrix(1, 1, 0, NULL);
            mxSetFieldByNumber(result, 0, mxAddField(result, "words"), words);
        }
    } else {
        return NULL;
    }
    if (status != 0) {
        *error = error_detail(status, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return result;
}
