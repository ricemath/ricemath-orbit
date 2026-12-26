/* One stateless MEX gateway. Numeric fields broadcast in column-major order. */
#include <mex.h>
#include <math.h>
#include <string.h>
#include <stdio.h>
#include "ricemath_orbit.h"
#include "ricemath_orbit_uncertain.h"
#define COUNT(a) (sizeof(a) / sizeof((a)[0]))
typedef struct { int argument; const char *field; mwSize width; } ChannelSpec;
typedef int32_t (*Invoke)(const double *, double *, rm_orbit_error_detail *);
typedef int32_t (*MeasuredInvoke)(const double *, const double *, double, double *, double *,
                                  int32_t *, double *, rm_orbit_error_detail *);
typedef struct {
    const char *name; long arguments; const ChannelSpec *inputs; size_t nin;
    const ChannelSpec *outputs; size_t nout; Invoke wide; Invoke narrow;
    MeasuredInvoke measured_wide; MeasuredInvoke measured_narrow;
    long exact_argument_plus_one; const char *const *labels;
} Binding;
static void invalid(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:orbit:invalid_input", "%s", reason);
}
static double integer_value(double value, int unsigned_value) {
    if (!isfinite(value) || trunc(value) != value || value > (unsigned_value ? 4294967295.0 : 2147483647.0)
        || value < (unsigned_value ? 0.0 : -2147483648.0)) { invalid("integer argument out of range"); }
    return value;
}
#include "ricemath_orbit_mex_table.h"
/* The numeric check of the plain call; NULL (with the reason) when it fails. */
static const mxArray *channel_try(const mxArray *input, const ChannelSpec *spec, const char **why) {
    const mxArray *value = input;
    if (spec->field[0] != '\0') {
        if (!mxIsStruct(input) || mxGetNumberOfElements(input) != 1) { *why = "expected scalar struct"; return NULL; }
        value = mxGetField(input, 0, spec->field);
    }
    if (value == NULL || (!mxIsDouble(value) && !mxIsSingle(value)) || mxIsComplex(value)
        || mxIsSparse(value)) { *why = "expected real full single or double array"; return NULL; }
    return value;
}
static void merge_shape(const mxArray *value, mwSize width, mwSize *shape, mwSize *rank) {
    mwSize skip = width > 1 ? 1 : 0;
    mwSize count = mxGetNumberOfDimensions(value) - skip;
    if (count > 31) { invalid("at most 31 broadcast dimensions"); }
    if (count > *rank) { *rank = count; }
    for (mwSize dim = 0; dim < count; ++dim) {
        mwSize size = mxGetDimensions(value)[dim + skip];
        if (shape[dim] != size && shape[dim] != 1 && size != 1) { invalid("incompatible shapes"); }
        if (size != 1) { shape[dim] = size; }
    }
}
static double read_value(const mxArray *value, mwSize width, mwSize component,
                         mwSize index, const mwSize *shape, mwSize rank) {
    mwSize offset = component;
    mwSize stride = width;
    mwSize skip = width > 1 ? 1 : 0;
    mwSize count = mxGetNumberOfDimensions(value) - skip;
    for (mwSize dim = 0; dim < rank; ++dim) {
        mwSize size = dim < count ? mxGetDimensions(value)[dim + skip] : 1;
        if (size != 1) { offset += (index % shape[dim]) * stride; }
        index /= shape[dim]; stride *= size;
    }
    if (mxIsSingle(value)) { return (double)((const float *)mxGetData(value))[offset]; }
    return ((const double *)mxGetData(value))[offset];
}
static mxArray *make_output(const ChannelSpec *spec, const mwSize *shape, mwSize rank, int narrow) {
    mwSize dims[33];
    mwSize extra = spec->width > 1 ? 1 : 0;
    dims[0] = spec->width;
    for (mwSize dim = 0; dim < rank; ++dim) { dims[dim + extra] = shape[dim]; }
    return mxCreateNumericArray(rank + extra, dims, narrow ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
}
static void put_output(const mxArray *output, mwSize width, mwSize index, const double *out) {
    for (mwSize part = 0; part < width; ++part) {
        mwSize target = index * width + part;
        if (mxIsSingle(output)) { ((float *)mxGetData(output))[target] = (float)out[part]; }
        else { ((double *)mxGetData(output))[target] = out[part]; }
    }
}
static void set_number(mxArray *value, const char *name, double number) {
    mxSetFieldByNumber(value, 0, mxAddField(value, name), mxCreateDoubleScalar(number));
}
static void set_text(mxArray *value, const char *name, const char *text) {
    mxSetFieldByNumber(value, 0, mxAddField(value, name), mxCreateString(text));
}
static mxArray *error_detail(int32_t status, const rm_orbit_error_detail *detail) {
    mxArray *record = mxCreateStructMatrix(1, 1, 0, NULL);
    set_number(record, "status", (double)status);
    set_number(record, "code", (double)detail->code);
    set_number(record, "set", (double)detail->set);
    set_text(record, "kind_name", rm_orbit_error_kind_name(status));
    set_text(record, "field", detail->field);
    set_text(record, "reason", detail->reason);
    const char *names[] = {"expected", "found", "index"};
    const uint64_t numbers[] = {detail->expected, detail->found, detail->index};
    for (size_t index = 0; index < COUNT(names); ++index) {
        if ((detail->set & (1u << index)) != 0) {
            mxArray *numeric_field = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            *(uint64_t *)mxGetData(numeric_field) = numbers[index];
            mxSetFieldByNumber(record, 0, mxAddField(record, names[index]), numeric_field);
        }
    }
    if ((detail->set & RM_ORBIT_DETAIL_EXPECTED_VALUE) != 0) {
        set_number(record, "expected_value", detail->expected_value);
    }
    if ((detail->set & RM_ORBIT_DETAIL_FOUND_VALUE) != 0) {
        set_number(record, "found_value", detail->found_value);
    }
    return record;
}
static void discard_output(mxArray *record, mxArray *scalar) {
    mxDestroyArray(record != NULL ? record : scalar);
}
static void finish_error(mxArray *error, int outputs, mxArray *results[]) {
    if (error == NULL) { return; }
    if (outputs == 2) { mxDestroyArray(results[1]); results[1] = error; }
    else { mxDestroyArray(error); }
}
/* ---- Measured path: only reached after the numeric check of a plain call has failed. ---- */
static int real_scalar(const mxArray *value) {
    return value != NULL && (mxIsDouble(value) || mxIsSingle(value)) && !mxIsComplex(value)
        && !mxIsSparse(value) && mxGetNumberOfElements(value) == 1;
}
static double scalar_of(const mxArray *value) {
    return mxIsSingle(value) ? (double)*(const float *)mxGetData(value) : *(const double *)mxGetData(value);
}
static void bad_label(const char *label, const char *text) {
    char message[160];
    (void)snprintf(message, sizeof(message), "%s%s", label, text);
    invalid(message);
}
/* One input slot: a real scalar number, or a scalar struct with value and std_dev. */
static void measured_slot(const mxArray *item, const char *label, double *value, double *dev, int *narrow) {
    if (item != NULL && mxIsStruct(item)) {
        if (mxGetNumberOfElements(item) != 1) { bad_label(label, " must be a scalar struct, not a struct array"); }
        const mxArray *v = mxGetField(item, 0, "value");
        const mxArray *d = mxGetField(item, 0, "std_dev");
        if (!real_scalar(v)) { bad_label(label, ".value must be a real scalar number"); }
        if (!real_scalar(d)) { bad_label(label, ".std_dev is required and must be a real scalar number"); }
        *value = scalar_of(v); *dev = scalar_of(d);
        if (!isfinite(*dev) || *dev < 0.0) { bad_label(label, ".std_dev must be finite and not negative"); }
        *narrow |= mxIsSingle(v) || mxIsSingle(d);
        return;
    }
    if (!real_scalar(item)) { bad_label(label, " must be a real scalar number or a struct with value and std_dev"); }
    *value = scalar_of(item); *dev = 0.0; *narrow |= mxIsSingle(item);
}
static void sanitized(const char *label, char *name, size_t size) {
    size_t used = 0;
    for (size_t index = 0; label[index] != '\0' && used + 1 < size; ++index) {
        char c = label[index];
        if (c == '[') { c = '_'; } else if (c == ']') { continue; }
        name[used++] = c;
    }
    name[used] = '\0';
}
static mxArray *shaped(const double *flat, const Binding *binding, size_t *cursor) {
    if (binding->outputs[0].field[0] == '\0') { return mxCreateDoubleScalar(flat[(*cursor)++]); }
    mxArray *record = mxCreateStructMatrix(1, 1, 0, NULL);
    for (size_t ch = 0; ch < binding->nout; ++ch) {
        mwSize width = binding->outputs[ch].width;
        mxArray *field = mxCreateDoubleMatrix(width, 1, mxREAL);
        for (mwSize part = 0; part < width; ++part) { mxGetPr(field)[part] = flat[(*cursor)++]; }
        mxSetFieldByNumber(record, 0, mxAddField(record, binding->outputs[ch].field), field);
    }
    return record;
}
static void output_label(const Binding *binding, size_t flat, char *label, size_t size) {
    size_t seen = 0;
    for (size_t ch = 0; ch < binding->nout; ++ch) {
        size_t width = (size_t)binding->outputs[ch].width;
        if (flat < seen + width) {
            const char *field = binding->outputs[ch].field[0] != '\0' ? binding->outputs[ch].field : "value";
            if (width == 1) { (void)snprintf(label, size, "%s", field); }
            else { (void)snprintf(label, size, "%s[%d]", field, (int)(flat - seen)); }
            return;
        }
        seen += width;
    }
}
/* True when a failed slot holds a struct where a number belongs: only then is the call measured. */
static int has_measured_struct(const Binding *binding, const mxArray *const *args) {
    for (size_t ch = 0; ch < binding->nin; ++ch) {
        const ChannelSpec *spec = &binding->inputs[ch];
        const mxArray *item = args[spec->argument];
        if (spec->field[0] != '\0') {
            if (!mxIsStruct(item) || mxGetNumberOfElements(item) != 1) { continue; }
            item = mxGetField(item, 0, spec->field);
        }
        if (item != NULL && mxIsStruct(item)) { return 1; }
    }
    return 0;
}
typedef struct { double value[16]; double dev[16]; double revs; size_t count; int narrow; } Measured;
static const mxArray *slot_item(const ChannelSpec *spec, const mxArray *arg) {
    if (spec->field[0] == '\0') { return arg; }
    if (!mxIsStruct(arg) || mxGetNumberOfElements(arg) != 1) { invalid("expected scalar struct"); }
    return mxGetField(arg, 0, spec->field);
}
static void read_measured(const Binding *binding, const mxArray *const *args, Measured *m) {
    for (size_t ch = 0; ch < binding->nin; ++ch) {
        const ChannelSpec *spec = &binding->inputs[ch];
        const mxArray *item = slot_item(spec, args[spec->argument]);
        if (spec->width != 1) { invalid("measured inputs take scalar fields only"); }
        if (binding->exact_argument_plus_one == spec->argument + 1) {
            if (!real_scalar(item)) { invalid("integer argument must be an exact number, not a measured struct"); }
            m->revs = integer_value(scalar_of(item), 1);
            continue;
        }
        measured_slot(item, binding->labels[m->count], &m->value[m->count], &m->dev[m->count], &m->narrow);
        ++m->count;
    }
}
static size_t total_width(const Binding *binding) {
    size_t outputs = 0;
    for (size_t ch = 0; ch < binding->nout; ++ch) { outputs += (size_t)binding->outputs[ch].width; }
    return outputs;
}
static const char *limit_label(const Binding *binding, size_t count, int32_t note) {
    int at = note / 256 - 1;
    return at >= 0 && (size_t)at < count ? binding->labels[at] : "input";
}
typedef struct { double *value; double *dev; double *grad; const int32_t *note; } Results;
/* Marks unavailable outputs with NaN and records reasons; returns how many were lost. */
static size_t mark_notes(const Binding *binding, size_t count, const Results *r, mxArray *limits, mxArray *reasons) {
    size_t lost = 0;
    size_t outputs = total_width(binding);
    for (size_t k = 0; k < outputs; ++k) {
        int kind = r->note[k] % 256;
        char label[96];
        char key[96];
        output_label(binding, k, label, sizeof(label));
        sanitized(label, key, sizeof(key));
        if (kind == RM_ORBIT_NOTE_UNAVAILABLE) {
            ++lost;
            r->value[k] = NAN;
            r->dev[k] = NAN;
            for (size_t j = 0; j < count; ++j) { r->grad[k * count + j] = NAN; }
            set_text(reasons, key, "unavailable: a jump at a seam is larger than the safe step");
        } else if (kind == RM_ORBIT_NOTE_NEAR_LIMIT) {
            set_text(limits, key, limit_label(binding, count, r->note[k]));
        }
    }
    return lost;
}
static void warn_limits(const Binding *binding, size_t count, const int32_t *note) {
    size_t outputs = total_width(binding);
    for (size_t k = 0; k < outputs; ++k) {
        if (note[k] % 256 != RM_ORBIT_NOTE_NEAR_LIMIT) { continue; }
        char label[96];
        output_label(binding, k, label, sizeof(label));
        mexWarnMsgIdAndTxt("ricemath:orbit:near_limit",
            "near_limit: %s input %s is within two standard deviations of a limit (output %s)",
            binding->name, limit_label(binding, count, note[k]), label);
    }
}
static mxArray *gradient_matrix(const double *grad, size_t outputs, size_t count) {
    mxArray *matrix = mxCreateDoubleMatrix((mwSize)outputs, (mwSize)count, mxREAL);
    for (size_t k = 0; k < outputs; ++k) {
        for (size_t j = 0; j < count; ++j) { mxGetPr(matrix)[j * outputs + k] = grad[k * count + j]; }
    }
    return matrix;
}
static void add_or_drop(mxArray *result, const char *name, mxArray *extra) {
    if (mxGetNumberOfFields(extra) > 0) { mxSetFieldByNumber(result, 0, mxAddField(result, name), extra); }
    else { mxDestroyArray(extra); }
}
static mxArray *measured_result(const Binding *binding, size_t count, const Results *r) {
    mxArray *limits = mxCreateStructMatrix(1, 1, 0, NULL);
    mxArray *reasons = mxCreateStructMatrix(1, 1, 0, NULL);
    size_t outputs = total_width(binding);
    if (mark_notes(binding, count, r, limits, reasons) == outputs) {
        mxDestroyArray(limits);
        mxDestroyArray(reasons);
        mexErrMsgIdAndTxt("ricemath:orbit:no_value", "no value: %s: no output is available", binding->name);
    }
    warn_limits(binding, count, r->note);
    mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
    size_t cursor = 0;
    mxSetFieldByNumber(result, 0, mxAddField(result, "value"), shaped(r->value, binding, &cursor));
    cursor = 0;
    mxSetFieldByNumber(result, 0, mxAddField(result, "std_dev"), shaped(r->dev, binding, &cursor));
    mxSetFieldByNumber(result, 0, mxAddField(result, "gradient"), gradient_matrix(r->grad, outputs, count));
    add_or_drop(result, "near_limit", limits);
    add_or_drop(result, "unavailable", reasons);
    return result;
}
static mxArray *run_measured(const Binding *binding, const mxArray *const *args, mxArray **error) {
    Measured m = {{0}, {0}, 0.0, 0, 0};
    read_measured(binding, args, &m);
    double out_value[8] = {0};
    double out_dev[8] = {0};
    double grad[128] = {0};
    int32_t note[8] = {0};
    rm_orbit_error_detail detail = {0};
    int32_t status = (m.narrow ? binding->measured_narrow : binding->measured_wide)(
        m.value, m.dev, m.revs, out_value, out_dev, note, grad, &detail);
    if (status != 0) { *error = error_detail(status, &detail); return mxCreateDoubleMatrix(0, 0, mxREAL); }
    const Results results = {out_value, out_dev, grad, note};
    return measured_result(binding, m.count, &results);
}
typedef struct { const mxArray *inputs[32]; mwSize shape[32]; mwSize rank; mwSize total; int narrow; } Plain;
/* Plain numeric check of every slot; returns 0 (with the reason) when one fails. */
static int plain_inputs(const Binding *binding, const mxArray *const *args, Plain *p, const char **why) {
    for (size_t ch = 0; ch < binding->nin; ++ch) {
        const ChannelSpec *spec = &binding->inputs[ch];
        p->inputs[ch] = channel_try(args[spec->argument], spec, why);
        if (p->inputs[ch] == NULL) { return 0; }
        if (spec->width > 1 && mxGetDimensions(p->inputs[ch])[0] != spec->width) { invalid("expected 3-by-... vector"); }
        p->narrow |= mxIsSingle(p->inputs[ch]);
        merge_shape(p->inputs[ch], spec->width, p->shape, &p->rank);
    }
    for (mwSize dim = 0; dim < p->rank; ++dim) { p->total *= p->shape[dim]; }
    return 1;
}
/* Evaluates every element; returns the C status (0 on success). */
static int32_t evaluate(const Binding *binding, const Plain *p, mxArray *const *outputs, mxArray **error) {
    for (mwSize index = 0; index < p->total; ++index) {
        double in[96] = {0};
        double out[48] = {0};
        mwSize offset = 0;
        for (size_t ch = 0; ch < binding->nin; ++ch) {
            for (mwSize part = 0; part < binding->inputs[ch].width; ++part) {
                in[offset++] = read_value(p->inputs[ch], binding->inputs[ch].width, part, index, p->shape, p->rank);
            }
        }
        rm_orbit_error_detail detail = {0};
        int32_t status = (p->narrow ? binding->narrow : binding->wide)(in, out, &detail);
        if (status != 0) { *error = error_detail(status, &detail); return status; }
        offset = 0;
        for (size_t ch = 0; ch < binding->nout; ++ch) {
            put_output(outputs[ch], binding->outputs[ch].width, index, &out[offset]);
            offset += binding->outputs[ch].width;
        }
    }
    return 0;
}
static mxArray *run(const Binding *binding, const mxArray *const *args, mxArray **error) {
    Plain p = {{NULL}, {1}, 2, 1, 0};
    for (size_t dim = 0; dim < COUNT(p.shape); ++dim) { p.shape[dim] = 1; }
    const char *why = "";
    if (!plain_inputs(binding, args, &p, &why)) {
        if (binding->measured_wide != NULL && has_measured_struct(binding, args)) { return run_measured(binding, args, error); }
        invalid(why);
    }
    mxArray *outputs[8] = {NULL};
    mxArray *result = binding->outputs[0].field[0] == '\0' ? NULL : mxCreateStructMatrix(1, 1, 0, NULL);
    for (size_t ch = 0; ch < binding->nout; ++ch) {
        outputs[ch] = make_output(&binding->outputs[ch], p.shape, p.rank, p.narrow);
        if (result != NULL) { mxSetFieldByNumber(result, 0, mxAddField(result, binding->outputs[ch].field), outputs[ch]); }
    }
    if (evaluate(binding, &p, outputs, error) != 0) {
        discard_output(result, outputs[0]);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return result == NULL ? outputs[0] : result;
}
#include "mex_tle.h"
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof(name)) != 0) {
        invalid("expected command name and at most two outputs"); return;
    }
    mxArray *error = NULL;
    if (nlhs == 2) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (strcmp(name, "version") == 0 && nrhs == 1) { plhs[0] = mxCreateString(rm_orbit_version()); return; }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(1, COUNT(bindings) + 4);
        for (size_t index = 0; index < COUNT(bindings); ++index) {
            mxSetCell(plhs[0], (mwIndex)index, mxCreateString(bindings[index].name));
        }
        mxSetCell(plhs[0], COUNT(bindings), mxCreateString("version"));
        mxSetCell(plhs[0], COUNT(bindings) + 1, mxCreateString("tle_checksum"));
        mxSetCell(plhs[0], COUNT(bindings) + 2, mxCreateString("parse_tle"));
        mxSetCell(plhs[0], COUNT(bindings) + 3, mxCreateString("sgp4_init"));
        return;
    }
    plhs[0] = tle_command(name, nrhs - 1, &prhs[1], &error);
    if (plhs[0] != NULL) { finish_error(error, nlhs, plhs); return; }
    for (size_t index = 0; index < COUNT(bindings); ++index) {
        if (strcmp(name, bindings[index].name) == 0) {
            if (nrhs - 1 != bindings[index].arguments) { invalid("wrong argument count"); return; }
            plhs[0] = run(&bindings[index], &prhs[1], &error);
            finish_error(error, nlhs, plhs);
            return;
        }
    }
    invalid("unknown function");
}
