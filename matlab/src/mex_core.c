/* One stateless MEX gateway. Numeric fields broadcast in column-major order. */
#include <mex.h>
#include <math.h>
#include <string.h>
#include <stdio.h>
#include "ricemath_orbit.h"
#define COUNT(a) (sizeof(a) / sizeof((a)[0]))
typedef struct { int argument; const char *field; mwSize width; } ChannelSpec;
typedef int32_t (*Invoke)(const double *, double *, rm_orbit_error_detail *);
typedef struct {
    const char *name; int arguments; const ChannelSpec *inputs; size_t nin;
    const ChannelSpec *outputs; size_t nout; Invoke wide; Invoke narrow;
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
static const mxArray *channel(const mxArray *input, const ChannelSpec *spec) {
    const mxArray *value = input;
    if (spec->field[0] != '\0') {
        if (!mxIsStruct(input) || mxGetNumberOfElements(input) != 1) { invalid("expected scalar struct"); }
        value = mxGetField(input, 0, spec->field);
    }
    if (value == NULL || (!mxIsDouble(value) && !mxIsSingle(value)) || mxIsComplex(value)
        || mxIsSparse(value)) { invalid("expected real full single or double array"); }
    if (spec->width == 3 && mxGetDimensions(value)[0] != 3) { invalid("expected 3-by-... vector"); }
    return value;
}
static void merge_shape(const mxArray *value, mwSize width, mwSize *shape, mwSize *rank) {
    mwSize skip = width == 3 ? 1 : 0;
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
    mwSize skip = width == 3 ? 1 : 0;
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
    mwSize extra = spec->width == 3 ? 1 : 0;
    dims[0] = 3;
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
static mxArray *run(const Binding *binding, const mxArray *const *args, mxArray **error) {
    const mxArray *inputs[32];
    mxArray *outputs[8] = {NULL};
    mwSize shape[32];
    mwSize rank = 2;
    mwSize total = 1;
    int narrow = 0;
    for (size_t dim = 0; dim < COUNT(shape); ++dim) { shape[dim] = 1; }
    for (size_t ch = 0; ch < binding->nin; ++ch) {
        const ChannelSpec *spec = &binding->inputs[ch];
        inputs[ch] = channel(args[spec->argument], spec);
        narrow |= mxIsSingle(inputs[ch]); merge_shape(inputs[ch], spec->width, shape, &rank);
    }
    for (mwSize dim = 0; dim < rank; ++dim) { total *= shape[dim]; }
    mxArray *result = binding->outputs[0].field[0] == '\0' ? NULL : mxCreateStructMatrix(1, 1, 0, NULL);
    for (size_t ch = 0; ch < binding->nout; ++ch) {
        outputs[ch] = make_output(&binding->outputs[ch], shape, rank, narrow);
        if (result != NULL) {
            int field = mxAddField(result, binding->outputs[ch].field);
            mxSetFieldByNumber(result, 0, field, outputs[ch]);
        }
    }
    for (mwSize index = 0; index < total; ++index) {
        double in[64] = {0};
        double out[32] = {0};
        mwSize offset = 0;
        for (size_t ch = 0; ch < binding->nin; ++ch) {
            for (mwSize part = 0; part < binding->inputs[ch].width; ++part) {
                in[offset++] = read_value(inputs[ch], binding->inputs[ch].width, part, index, shape, rank);
            }
        }
        rm_orbit_error_detail detail = {0};
        int32_t status = (narrow ? binding->narrow : binding->wide)(in, out, &detail);
        if (status != 0) {
            *error = error_detail(status, &detail);
            discard_output(result, outputs[0]);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        offset = 0;
        for (size_t ch = 0; ch < binding->nout; ++ch) {
            put_output(outputs[ch], binding->outputs[ch].width, index, &out[offset]);
            offset += binding->outputs[ch].width;
        }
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
