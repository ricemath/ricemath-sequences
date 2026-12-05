/* MEX gateway. Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_sequences.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
typedef struct {
    const char *name;
    int inputs;
    int outputs;
    int32_t (*call)(const double *, double *, RmSequencesErrorDetail *);
    mxArray *(*vector_call)(const mxArray **);
} Binding;
static double checked(double value, int bits, const char *field)
{
    if (!isfinite(value) || value < 0 || value >= ldexp(1.0, bits) || floor(value) != value) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "%s: integer outside C range", field);
    }
    return value;
}
static double integer_value(double value, int bits, int is_signed, const char *field)
{
    if (is_signed != 0) {
        if (isfinite(value) && value >= -ldexp(1.0, bits - 1) &&
            value < ldexp(1.0, bits - 1) && floor(value) == value) { return value; }
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "%s: integer outside C range", field);
    }
    return checked(value, bits, field);
}
static size_t vector_length(const mxArray *value)
{
    if (!mxIsDouble(value) || mxIsComplex(value) || mxIsSparse(value) ||
        mxGetNumberOfDimensions(value) != 2 ||
        (mxGetNumberOfElements(value) != 0 && mxGetM(value) != 1 && mxGetN(value) != 1)) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Expected a full real vector");
    }
    return (size_t) mxGetNumberOfElements(value);
}
static double scalar_value(const mxArray *value)
{
    if (vector_length(value) != 1) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Expected a scalar");
    }
    return mxGetScalar(value);
}
static void *storage(size_t length, size_t width)
{
    if (length > (size_t) PTRDIFF_MAX / width) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Buffer length exceeds C range");
    }
    return mxCalloc(length == 0 ? 1 : length, width);
}
static void check_status(int32_t status, const RmSequencesErrorDetail *detail)
{
    if (status != 0) {
        char identifier[80];
        (void) snprintf(identifier, sizeof(identifier), "ricemath:sequences:%s",
                        rm_sequences_error_kind_name(status));
        mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
    }
}
static mxArray *option_result(mxArray *out, double found)
{
    const char *fields[] = {"out", "found"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetField(result, 0, "out", out);
    mxSetField(result, 0, "found", mxCreateDoubleScalar(found));
    return result;
}
#include "ricemath_sequences_mex_table.h"
static const size_t binding_count = sizeof(bindings) / sizeof(bindings[0]);
static void validate(const Binding *binding, int nrhs, const mxArray *prhs[])
{
    if (nrhs != binding->inputs + 1) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Incorrect argument count");
    }
    for (int arg = 1; arg < nrhs; ++arg) {
        if (!mxIsDouble(prhs[arg]) || mxIsComplex(prhs[arg]) || mxIsSparse(prhs[arg])) {
            mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Expected full real doubles");
        }
        if (mxGetNumberOfDimensions(prhs[arg]) != mxGetNumberOfDimensions(prhs[1]) ||
            memcmp(mxGetDimensions(prhs[arg]), mxGetDimensions(prhs[1]),
                   (size_t) mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Input shapes differ");
        }
    }
}
static mxArray *evaluate(const Binding *binding, int nrhs, const mxArray *prhs[])
{
    if (binding->vector_call != NULL) {
        if (nrhs != binding->inputs + 1) {
            mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Incorrect argument count");
        }
        return binding->vector_call(prhs + 1);
    }
    validate(binding, nrhs, prhs);
    mxArray *values[2] = {NULL, NULL};
    for (int field = 0; field < binding->outputs && field < 2; ++field) {
        values[field] = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
                                            mxGetDimensions(prhs[1]), mxDOUBLE_CLASS, mxREAL);
    }
    for (size_t index = 0; index < mxGetNumberOfElements(prhs[1]); ++index) {
        double args[2] = {0, 0};
        for (int arg = 0; arg < binding->inputs && arg < 2; ++arg) {
            args[arg] = mxGetPr(prhs[arg + 1])[index];
        }
        double output[2] = {0, 0};
        RmSequencesErrorDetail detail = {0};
        const int32_t status = binding->call(args, output, &detail);
        if (status != 0) {
            char identifier[80];
            (void) snprintf(identifier, sizeof(identifier), "ricemath:sequences:%s",
                            rm_sequences_error_kind_name(status));
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
        }
        for (int field = 0; field < binding->outputs && field < 2; ++field) {
            mxGetPr(values[field])[index] = output[field];
        }
    }
    if (binding->outputs == 1) { return values[0]; }
    const char *fields[] = {"out", "found"};
    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);
    mxSetField(result, 0, "out", values[0]);
    mxSetField(result, 0, "found", values[1]);
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[80];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Expected a function name and one output");
    }
    mxArray *result = NULL;
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        result = mxCreateString(rm_sequences_version());
    } else if (strcmp(name, "functions") == 0 && nrhs == 1) {
        result = mxCreateCellMatrix(1, (mwSize) (binding_count + 1));
        for (size_t index = 0; index < binding_count; ++index) {
            mxSetCell(result, (mwIndex) index, mxCreateString(bindings[index].name));
        }
        mxSetCell(result, (mwIndex) binding_count, mxCreateString("version"));
    } else {
        for (size_t index = 0; index < binding_count; ++index) {
            if (strcmp(name, bindings[index].name) == 0) {
                result = evaluate(&bindings[index], nrhs, prhs);
                break;
            }
        }
    }
    if (result == NULL) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Unknown function or invalid command");
    }
    if (nlhs == 0) { mxDestroyArray(result); } else { plhs[0] = result; }
}
