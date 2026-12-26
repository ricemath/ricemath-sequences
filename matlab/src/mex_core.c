/* MEX gateway. Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_sequences.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
typedef struct { int32_t status; RmSequencesErrorDetail detail; } CallError;
typedef struct { const uint64_t *words; size_t used; size_t length; } Reader;
typedef struct { uint64_t *words; size_t used; } Writer;
typedef struct {
    const char *name;
    int inputs;
    int outputs;
    int32_t (*call)(const double *, double *, RmSequencesErrorDetail *);
    mxArray *(*vector_call)(const mxArray **, CallError *);
    mxArray *(*exact_call)(Reader *, CallError *);
} Binding;
static uint64_t read_word(Reader *reader)
{
    if (reader->used >= reader->length) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Missing exact slot");
    }
    return reader->words[reader->used++];
}
static double read_number(Reader *reader)
{
    const uint64_t word = read_word(reader);
    double value = 0;
    memcpy(&value, &word, sizeof(value));
    return value;
}
static size_t read_length(Reader *reader)
{
    const double value = read_number(reader);
    if (!isfinite(value) || value < 0 || value > 16777216 || floor(value) != value) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Invalid exact buffer length");
    }
    return (size_t) value;
}
static rm_sequences_u128 read_wide(Reader *reader)
{
    const rm_sequences_u128 low = read_word(reader);
    return low | ((rm_sequences_u128) read_word(reader) << 64);
}
static void reader_end(const Reader *reader)
{
    if (reader->used != reader->length) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Extra exact slots");
    }
}
static void write_word(Writer *writer, uint64_t value)
{
    writer->words[writer->used++] = value;
}
static void write_number(Writer *writer, double value)
{
    uint64_t word = 0;
    memcpy(&word, &value, sizeof(word));
    write_word(writer, word);
}
static void write_wide(Writer *writer, rm_sequences_u128 value)
{
    write_word(writer, (uint64_t) value);
    write_word(writer, (uint64_t) (value >> 64));
}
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
    return mxGetNumberOfElements(value);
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
static mxArray *error_result(const CallError *error)
{
    if (error->status == 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
    const RmSequencesErrorDetail *detail = &error->detail;
    const char *fields[] = {"status", "kind_name", "code", "set", "field", "reason"};
    mxArray *result = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double) error->status));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_sequences_error_kind_name(error->status)));
    mxSetField(result, 0, "code", mxCreateDoubleScalar((double) detail->code));
    mxSetField(result, 0, "set", mxCreateDoubleScalar((double) detail->set));
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    const char *numeric[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    for (unsigned int index = 0; index < 5; ++index) {
        if ((detail->set & (UINT32_C(1) << index)) == 0) { continue; }
        (void) mxAddField(result, numeric[index]);
        mxArray *value = NULL;
        if (index < 3) {
            value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
            memcpy(mxGetData(value), &integers[index], sizeof(uint64_t));
        } else {
            value = mxCreateDoubleScalar(index == 3 ? detail->expected_value : detail->found_value);
        }
        mxSetField(result, 0, numeric[index], value);
    }
    return result;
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
static mxArray *evaluate_scalar(const Binding *binding, int nrhs, const mxArray *prhs[],
                         CallError *error)
{
    validate(binding, nrhs, prhs);
    mxArray *values[2] = {NULL, NULL};
    for (int field = 0; field < binding->outputs && field < 2; ++field) {
        values[field] = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
                                            mxGetDimensions(prhs[1]), mxDOUBLE_CLASS, mxREAL);
    }
    for (size_t index = 0; index < mxGetNumberOfElements(prhs[1]); ++index) {
        double args[3] = {0, 0, 0};
        for (int arg = 0; arg < binding->inputs && arg < 3; ++arg) {
            args[arg] = mxGetPr(prhs[arg + 1])[index];
        }
        double output[2] = {0, 0};
        RmSequencesErrorDetail detail = {0};
        const int32_t status = binding->call(args, output, &detail);
        if (status != 0) {
            error->status = status;
            error->detail = detail;
            for (int field = 0; field < binding->outputs && field < 2; ++field) {
                mxDestroyArray(values[field]);
            }
            return mxCreateDoubleMatrix(0, 0, mxREAL);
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
static mxArray *evaluate(const Binding *binding, int nrhs, const mxArray *prhs[],
                         CallError *error)
{
    if (nrhs == 2 && mxIsStruct(prhs[1])) {
        const mxArray *slots = mxGetField(prhs[1], 0, "slots");
        if (slots == NULL || !mxIsUint64(slots) || mxIsComplex(slots) || mxIsSparse(slots)) {
            mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Expected uint64 exact slots");
        }
        Reader reader = {mxGetData(slots), 0, mxGetNumberOfElements(slots)};
        return binding->exact_call(&reader, error);
    }
    if (binding->vector_call != NULL) {
        if (nrhs != binding->inputs + 1) {
            mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Incorrect argument count");
        }
        return binding->vector_call(prhs + 1, error);
    }
    return evaluate_scalar(binding, nrhs, prhs, error);
}
static void throw_status(const CallError *error)
{
    char identifier[80];
    const int32_t kind = rm_sequences_error_kind(error->status);
    const char *prefix = rm_sequences_error_kind_name(error->status);
    if (kind == 1) { prefix = "invalid input "; }
    if (kind == 3) { prefix = "no value"; }
    (void) snprintf(identifier, sizeof(identifier), "ricemath:sequences:%s",
                    rm_sequences_error_kind_name(error->status));
    mexErrMsgIdAndTxt(identifier, "%s%s: %s", prefix, error->detail.field, error->detail.reason);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[80];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Expected a function name and at most two outputs");
    }
    mxArray *result = NULL;
    CallError error = {0};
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
                result = evaluate(&bindings[index], nrhs, prhs, &error);
                break;
            }
        }
    }
    if (result == NULL) {
        mexErrMsgIdAndTxt("ricemath:sequences:invalid_input", "Unknown function or invalid command");
    }
    if (error.status != 0 && nlhs < 2) {
        mxDestroyArray(result);
        throw_status(&error);
    }
    if (nlhs == 2) { plhs[1] = error_result(&error); }
    if (nlhs == 0) { mxDestroyArray(result); } else { plhs[0] = result; }
}
