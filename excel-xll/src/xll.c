/* Excel XLL (64-bit Windows) over the static library of capi/. */
#include <windows.h>

#include <string.h>

#include "ricemath_sequences.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define CATEGORY "ricemath sequences"
#define STR_CAP 256U

typedef int32_t (*FnNU64)(uint64_t, uint64_t *, RmSequencesErrorDetail *);
typedef int32_t (*FnNI8)(uint64_t, int8_t *, RmSequencesErrorDetail *);
typedef int32_t (*FnKNU64)(uint32_t, uint64_t, uint64_t *, RmSequencesErrorDetail *);

static _Thread_local XLOPER12 g_result;

static int excel12v(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result) {
  static Excel12vProc proc = NULL;
  if (proc == NULL) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (address == NULL) {
      return -1;
    }
    memcpy((void *)&proc, (const void *)&address, sizeof proc);
  }
  return proc(xlfn, count, opers, result);
}

static XLOPER12 *set_num(double value) {
  g_result.val.num = value;
  g_result.xltype = xltypeNum;
  return &g_result;
}

static XLOPER12 *set_err(int32_t code) {
  g_result.val.err = code;
  g_result.xltype = xltypeErr;
  return &g_result;
}

/* Invalid input and no value are #NUM!; every other status is #VALUE!. */
static XLOPER12 *status_error(int32_t status) {
  int32_t kind = status & 255;
  if (kind == RM_SEQUENCES_INVALID_INPUT || kind == RM_SEQUENCES_NO_VALUE) {
    return set_err(xlerrNum);
  }
  return set_err(xlerrValue);
}

static int to_u64(double d, uint64_t max, uint64_t *out) {
  if (!(d >= 0.0) || !(d < 18446744073709551616.0)) {
    return 0;
  }
  *out = (uint64_t)d;
  return (double)*out == d && *out <= max;
}

static XLOPER12 *run_n_u64(FnNU64 fn, double n) {
  uint64_t arg = 0;
  uint64_t out = 0;
  if (!to_u64(n, UINT64_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn(arg, &out, NULL);
  return status == RM_SEQUENCES_OK ? set_num((double)out) : status_error(status);
}

static XLOPER12 *run_n_i8(FnNI8 fn, double n) {
  uint64_t arg = 0;
  int8_t out = 0;
  if (!to_u64(n, UINT64_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn(arg, &out, NULL);
  return status == RM_SEQUENCES_OK ? set_num((double)out) : status_error(status);
}

static XLOPER12 *run_kn_u64(FnKNU64 fn, double k, double n) {
  uint64_t karg = 0;
  uint64_t arg = 0;
  uint64_t out = 0;
  if (!to_u64(k, UINT32_MAX, &karg) || !to_u64(n, UINT64_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn((uint32_t)karg, arg, &out, NULL);
  return status == RM_SEQUENCES_OK ? set_num((double)out) : status_error(status);
}

#define CAP 128U
#define BAD ((size_t)-1)
#define CELL_TYPE 0x0fffU
typedef RmSequencesErrorDetail Detail;
typedef rm_sequences_i128 I128;
typedef int32_t (*FnNU32)(uint64_t, uint32_t *, Detail *);
typedef int32_t (*FnNBool)(uint64_t, int32_t *, Detail *);
typedef int32_t (*FnN32U64)(uint32_t, uint64_t *, Detail *);
typedef int32_t (*FnNNU64)(uint64_t, uint64_t, uint64_t *, Detail *);
typedef int32_t (*FnKKU64)(uint32_t, uint32_t, uint64_t *, Detail *);
typedef int32_t (*FnKNFound)(uint32_t, uint64_t, uint64_t *, int32_t *, Detail *);
typedef int32_t (*FnWideFound)(rm_sequences_u128, uint32_t *, int32_t *, Detail *);
typedef int32_t (*FnOutU64)(uint64_t *, size_t, Detail *);
typedef int32_t (*FnAO)(const I128 *, size_t, I128 *, size_t, Detail *);
typedef int32_t (*FnAOW)(const I128 *, size_t, I128 *, size_t, I128 *, size_t, Detail *);
typedef int32_t (*FnBM)(const uint64_t *, size_t, uint64_t, uint64_t *, size_t, uint64_t *, size_t,
                        size_t *, Detail *);
typedef int32_t (*FnGuess)(const I128 *, size_t, I128 *, size_t, uint64_t *, size_t, size_t *,
                           int32_t *, Detail *);
typedef int32_t (*FnLRN)(const I128 *, size_t, const I128 *, size_t, uint64_t, I128 *, size_t,
                         I128 *, Detail *);
typedef int32_t (*FnLRNM)(const uint64_t *, size_t, const uint64_t *, size_t, uint64_t, uint64_t,
                          uint64_t *, size_t, uint64_t *, Detail *);

static _Thread_local XLOPER12 g_cells[CAP];

static XLOPER12 *num_or(int32_t status, double value) {
  return status == RM_SEQUENCES_OK ? set_num(value) : status_error(status);
}

static XLOPER12 *found_or(int32_t status, int32_t found, double value) {
  if (status != RM_SEQUENCES_OK) {
    return status_error(status);
  }
  return found != 0 ? set_num(value) : set_err(xlerrNum);
}

/* A struct is a one-row xltypeMulti over the thread-local cells (no xlbitDLLFree). */
static XLOPER12 *set_row(const double *values, size_t count) {
  if (count == 0 || count > CAP) {
    return set_err(xlerrNum);
  }
  for (size_t i = 0; i < count; i++) {
    g_cells[i].val.num = values[i];
    g_cells[i].xltype = xltypeNum;
  }
  g_result.val.array.lparray = g_cells;
  g_result.val.array.rows = 1;
  g_result.val.array.columns = (int32_t)count;
  g_result.xltype = xltypeMulti;
  return &g_result;
}

static XLOPER12 *row_u64(const uint64_t *values, size_t count) {
  double row[CAP] = {0};
  for (size_t i = 0; i < count && i < CAP; i++) {
    row[i] = (double)values[i];
  }
  return set_row(row, count);
}

static XLOPER12 *row_i128(const I128 *values, size_t count) {
  double row[CAP] = {0};
  for (size_t i = 0; i < count && i < CAP; i++) {
    row[i] = (double)values[i];
  }
  return set_row(row, count);
}

static size_t cells_of(const XLOPER12 *src, double *vals) {
  uint32_t type = src->xltype & CELL_TYPE;
  if (type == xltypeNum) {
    vals[0] = src->val.num;
    return 1;
  }
  if (type != xltypeMulti || src->val.array.lparray == NULL) {
    return BAD;
  }
  int64_t count = (int64_t)src->val.array.rows * (int64_t)src->val.array.columns;
  if (count < 1 || count > (int64_t)CAP) {
    return BAD;
  }
  for (int64_t i = 0; i < count; i++) {
    const XLOPER12 *cell = &src->val.array.lparray[i];
    if ((cell->xltype & CELL_TYPE) != xltypeNum) {
      return BAD;
    }
    vals[i] = cell->val.num;
  }
  return (size_t)count;
}

/* Read a number or a range as numbers; other operand types go through xlCoerce. */
static size_t read_list(XLOPER12 *q, double *vals) {
  if (q == NULL) {
    return BAD;
  }
  uint32_t type = q->xltype & CELL_TYPE;
  if (type == xltypeNum || type == xltypeMulti) {
    return cells_of(q, vals);
  }
  XLOPER12 want;
  XLOPER12 got;
  XLOPER12 *operands[2] = {q, &want};
  memset(&want, 0, sizeof want);
  memset(&got, 0, sizeof got);
  want.xltype = xltypeInt;
  want.val.w = xltypeMulti;
  if (excel12v(xlCoerce, 2, operands, &got) != xlretSuccess) {
    return BAD;
  }
  size_t count = cells_of(&got, vals);
  XLOPER12 *freed = &got;
  (void)excel12v(xlFree, 1, &freed, NULL);
  return count;
}

static int list_i128(XLOPER12 *q, I128 *out, size_t *count) {
  double v[CAP] = {0};
  *count = read_list(q, v);
  if (*count == BAD) {
    return 0;
  }
  for (size_t i = 0; i < *count; i++) {
    if (!(v[i] > -9.0e18) || !(v[i] < 9.0e18)) {
      return 0;
    }
    int64_t w = (int64_t)v[i];
    if ((double)w != v[i]) {
      return 0;
    }
    out[i] = (I128)w;
  }
  return 1;
}

static int list_u64(XLOPER12 *q, uint64_t *out, size_t *count) {
  double v[CAP] = {0};
  *count = read_list(q, v);
  if (*count == BAD) {
    return 0;
  }
  for (size_t i = 0; i < *count; i++) {
    if (!to_u64(v[i], UINT64_MAX, &out[i])) {
      return 0;
    }
  }
  return 1;
}

static XLOPER12 *run_n_u32(FnNU32 fn, double n) {
  uint64_t arg = 0;
  uint32_t out = 0;
  if (!to_u64(n, UINT64_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn(arg, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_n_bool(FnNBool fn, double n) {
  uint64_t arg = 0;
  int32_t out = 0;
  if (!to_u64(n, UINT64_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn(arg, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_n32_u64(FnN32U64 fn, double n) {
  uint64_t arg = 0;
  uint64_t out = 0;
  if (!to_u64(n, UINT32_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn((uint32_t)arg, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_nn_u64(FnNNU64 fn, double n, double k) {
  uint64_t narg = 0;
  uint64_t karg = 0;
  uint64_t out = 0;
  if (!to_u64(n, UINT64_MAX, &narg) || !to_u64(k, UINT64_MAX, &karg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn(narg, karg, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_kk_u64(FnKKU64 fn, double n, double k) {
  uint64_t narg = 0;
  uint64_t karg = 0;
  uint64_t out = 0;
  if (!to_u64(n, UINT32_MAX, &narg) || !to_u64(k, UINT32_MAX, &karg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn((uint32_t)narg, (uint32_t)karg, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_kn_found(FnKNFound fn, double s, double x) {
  uint64_t sarg = 0;
  uint64_t xarg = 0;
  uint64_t out = 0;
  int32_t found = 0;
  if (!to_u64(s, UINT32_MAX, &sarg) || !to_u64(x, UINT64_MAX, &xarg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn((uint32_t)sarg, xarg, &out, &found, NULL);
  return found_or(status, found, (double)out);
}

static XLOPER12 *run_wide_found(FnWideFound fn, double x) {
  uint64_t arg = 0;
  uint32_t out = 0;
  int32_t found = 0;
  if (!to_u64(x, UINT64_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn((rm_sequences_u128)arg, &out, &found, NULL);
  return found_or(status, found, (double)out);
}

static XLOPER12 *run_out_u64(FnOutU64 fn, double count) {
  uint64_t len = 0;
  uint64_t buffer[CAP] = {0};
  if (!to_u64(count, CAP, &len)) {
    return set_err(xlerrNum);
  }
  int32_t status = fn(buffer, (size_t)len, NULL);
  return status == RM_SEQUENCES_OK ? row_u64(buffer, (size_t)len) : status_error(status);
}

static XLOPER12 *run_ao(FnAO fn, XLOPER12 *a, double out_len) {
  I128 in[CAP] = {0};
  I128 out[CAP] = {0};
  size_t count = 0;
  uint64_t len = 0;
  if (!to_u64(out_len, CAP, &len)) {
    return set_err(xlerrNum);
  }
  if (!list_i128(a, in, &count)) {
    return set_err(xlerrValue);
  }
  int32_t status = fn(in, count, out, (size_t)len, NULL);
  return status == RM_SEQUENCES_OK ? row_i128(out, (size_t)len) : status_error(status);
}

static XLOPER12 *run_aow(FnAOW fn, XLOPER12 *a, double out_len, double work_len) {
  I128 in[CAP] = {0};
  I128 out[CAP] = {0};
  I128 work[CAP] = {0};
  size_t count = 0;
  uint64_t len = 0;
  uint64_t wlen = 0;
  if (!to_u64(out_len, CAP, &len) || !to_u64(work_len, CAP, &wlen)) {
    return set_err(xlerrNum);
  }
  if (!list_i128(a, in, &count)) {
    return set_err(xlerrValue);
  }
  int32_t status = fn(in, count, out, (size_t)len, work, (size_t)wlen, NULL);
  return status == RM_SEQUENCES_OK ? row_i128(out, (size_t)len) : status_error(status);
}

static XLOPER12 *run_bm(FnBM fn, XLOPER12 *seq, double p, double out_len, double work_len) {
  uint64_t in[CAP] = {0};
  uint64_t out[CAP] = {0};
  uint64_t work[CAP] = {0};
  size_t count = 0;
  size_t written = 0;
  uint64_t parg = 0;
  uint64_t len = 0;
  uint64_t wlen = 0;
  if (!to_u64(p, UINT64_MAX, &parg) || !to_u64(out_len, CAP, &len) ||
      !to_u64(work_len, CAP, &wlen)) {
    return set_err(xlerrNum);
  }
  if (!list_u64(seq, in, &count)) {
    return set_err(xlerrValue);
  }
  int32_t status = fn(in, count, parg, out, (size_t)len, work, (size_t)wlen, &written, NULL);
  return status == RM_SEQUENCES_OK ? row_u64(out, written) : status_error(status);
}

static XLOPER12 *run_guess(FnGuess fn, XLOPER12 *seq, double out_len, double work_len) {
  I128 in[CAP] = {0};
  I128 out[CAP] = {0};
  uint64_t work[CAP] = {0};
  size_t count = 0;
  size_t written = 0;
  int32_t found = 0;
  uint64_t len = 0;
  uint64_t wlen = 0;
  if (!to_u64(out_len, CAP, &len) || !to_u64(work_len, CAP, &wlen)) {
    return set_err(xlerrNum);
  }
  if (!list_i128(seq, in, &count)) {
    return set_err(xlerrValue);
  }
  int32_t status = fn(in, count, out, (size_t)len, work, (size_t)wlen, &written, &found, NULL);
  if (status != RM_SEQUENCES_OK) {
    return status_error(status);
  }
  return found != 0 ? row_i128(out, written) : set_err(xlerrNum);
}

static XLOPER12 *run_lrn(FnLRN fn, XLOPER12 *coeffs, XLOPER12 *init, double n, double work_len) {
  I128 c[CAP] = {0};
  I128 s[CAP] = {0};
  I128 work[CAP] = {0};
  I128 out = 0;
  size_t clen = 0;
  size_t slen = 0;
  uint64_t narg = 0;
  uint64_t wlen = 0;
  if (!to_u64(n, UINT64_MAX, &narg) || !to_u64(work_len, CAP, &wlen)) {
    return set_err(xlerrNum);
  }
  if (!list_i128(coeffs, c, &clen) || !list_i128(init, s, &slen)) {
    return set_err(xlerrValue);
  }
  int32_t status = fn(c, clen, s, slen, narg, work, (size_t)wlen, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_lrnm(FnLRNM fn, XLOPER12 *coeffs, XLOPER12 *init, double n, double p,
                          double work_len) {
  uint64_t c[CAP] = {0};
  uint64_t s[CAP] = {0};
  uint64_t work[CAP] = {0};
  uint64_t out = 0;
  size_t clen = 0;
  size_t slen = 0;
  uint64_t narg = 0;
  uint64_t parg = 0;
  uint64_t wlen = 0;
  if (!to_u64(n, UINT64_MAX, &narg) || !to_u64(p, UINT64_MAX, &parg) ||
      !to_u64(work_len, CAP, &wlen)) {
    return set_err(xlerrNum);
  }
  if (!list_u64(coeffs, c, &clen) || !list_u64(init, s, &slen)) {
    return set_err(xlerrValue);
  }
  int32_t status = fn(c, clen, s, slen, narg, parg, work, (size_t)wlen, &out, NULL);
  return num_or(status, (double)out);
}

#define DEFINE_N_U64(name) \
  XLL_EXPORT XLOPER12 *xll_##name(double n); \
  XLL_EXPORT XLOPER12 *xll_##name(double n) { return run_n_u64(rm_sequences_##name, n); }
#define DEFINE_N_I8(name) \
  XLL_EXPORT XLOPER12 *xll_##name(double n); \
  XLL_EXPORT XLOPER12 *xll_##name(double n) { return run_n_i8(rm_sequences_##name, n); }
#define DEFINE_KN_U64(name) \
  XLL_EXPORT XLOPER12 *xll_##name(double k, double n); \
  XLL_EXPORT XLOPER12 *xll_##name(double k, double n) { \
    return run_kn_u64(rm_sequences_##name, k, n); \
  }
/* The new sequence calls keep caller-selected scratch lengths bounded by CAP. */
static XLOPER12 *run_zigzag(double n, double work_len) {
  uint64_t arg = 0;
  uint64_t len = 0;
  uint64_t out = 0;
  rm_sequences_u128 work[CAP] = {0};
  if (!to_u64(n, UINT32_MAX, &arg) || !to_u64(work_len, CAP, &len)) {
    return set_err(xlerrNum);
  }
  int32_t status = rm_sequences_zigzag((uint32_t)arg, work, (size_t)len, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_prime_count(double x, double work_len) {
  uint64_t arg = 0;
  uint64_t len = 0;
  uint64_t out = 0;
  uint64_t work[CAP] = {0};
  if (!to_u64(x, UINT64_MAX, &arg) || !to_u64(work_len, CAP, &len)) {
    return set_err(xlerrNum);
  }
  int32_t status = rm_sequences_prime_count(arg, work, (size_t)len, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_zigzag_len(double n) {
  uint64_t arg = 0;
  size_t out = 0;
  if (!to_u64(n, UINT32_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = rm_sequences_zigzag_work_len((uint32_t)arg, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_prime_count_len(double x) {
  uint64_t arg = 0;
  size_t out = 0;
  if (!to_u64(x, UINT64_MAX, &arg)) {
    return set_err(xlerrNum);
  }
  int32_t status = rm_sequences_prime_count_work_len(arg, &out, NULL);
  return num_or(status, (double)out);
}

static XLOPER12 *run_abc_quality(double a, double b, double c) {
  uint64_t aarg = 0;
  uint64_t barg = 0;
  uint64_t carg = 0;
  double out = 0.0;
  if (!to_u64(a, UINT64_MAX, &aarg) || !to_u64(b, UINT64_MAX, &barg) ||
      !to_u64(c, UINT64_MAX, &carg)) {
    return set_err(xlerrNum);
  }
  int32_t status = rm_sequences_abc_quality(aarg, barg, carg, &out, NULL);
  return num_or(status, out);
}

static int set_text(XLOPER12 *op, XCHAR *buffer, const char *text);

static XLOPER12 *run_version(void) {
  static _Thread_local XCHAR text[STR_CAP];
  return set_text(&g_result, text, rm_sequences_version()) ? &g_result : set_err(xlerrValue);
}

/* One UDF of a shape: signature text (parameters) and the call of the helper. */
#define DEFINE_UDF(name, params, call) \
  XLL_EXPORT XLOPER12 *xll_##name params; \
  XLL_EXPORT XLOPER12 *xll_##name params { return call; }
#define DEFINE_N_U32(name) DEFINE_UDF(name, (double n), run_n_u32(rm_sequences_##name, n))
#define DEFINE_N_BOOL(name) DEFINE_UDF(name, (double n), run_n_bool(rm_sequences_##name, n))
#define DEFINE_N32_U64(name) DEFINE_UDF(name, (double n), run_n32_u64(rm_sequences_##name, n))
#define DEFINE_NN_U64(name) \
  DEFINE_UDF(name, (double n, double k), run_nn_u64(rm_sequences_##name, n, k))
#define DEFINE_KK_U64(name) \
  DEFINE_UDF(name, (double n, double k), run_kk_u64(rm_sequences_##name, n, k))
#define DEFINE_KN_FOUND(name) \
  DEFINE_UDF(name, (double s, double x), run_kn_found(rm_sequences_##name, s, x))
#define DEFINE_N128_FOUND(name) \
  DEFINE_UDF(name, (double x), run_wide_found(rm_sequences_##name, x))
#define DEFINE_OUT_U64(name) DEFINE_UDF(name, (double out), run_out_u64(rm_sequences_##name, out))
#define DEFINE_AO_I128(name) \
  DEFINE_UDF(name, (XLOPER12 * a, double out), run_ao(rm_sequences_##name, a, out))
#define DEFINE_AOW_I128(name) \
  DEFINE_UDF(name, (XLOPER12 * a, double out, double work), \
             run_aow(rm_sequences_##name, a, out, work))
#define DEFINE_BM(name) \
  DEFINE_UDF(name, (XLOPER12 * seq, double p, double out, double work), \
             run_bm(rm_sequences_##name, seq, p, out, work))
#define DEFINE_GUESS(name) \
  DEFINE_UDF(name, (XLOPER12 * seq, double out, double work), \
             run_guess(rm_sequences_##name, seq, out, work))
#define DEFINE_LRN(name) \
  DEFINE_UDF(name, (XLOPER12 * coeffs, XLOPER12 * init, double n, double work), \
             run_lrn(rm_sequences_##name, coeffs, init, n, work))
#define DEFINE_LRNM(name) \
  DEFINE_UDF(name, (XLOPER12 * coeffs, XLOPER12 * init, double n, double p, double work), \
             run_lrnm(rm_sequences_##name, coeffs, init, n, p, work))
#define DEFINE_ZIGZAG(name) DEFINE_UDF(name, (double n, double work), run_zigzag(n, work))
#define DEFINE_PRIME_COUNT(name) DEFINE_UDF(name, (double x, double work), run_prime_count(x, work))
#define DEFINE_ZIGZAG_LEN(name) DEFINE_UDF(name, (double n), run_zigzag_len(n))
#define DEFINE_PRIME_COUNT_LEN(name) DEFINE_UDF(name, (double x), run_prime_count_len(x))
#define DEFINE_ABC(name) DEFINE_UDF(name, (double a, double b, double c), run_abc_quality(a, b, c))
#define DEFINE_VERSION(name) DEFINE_UDF(name, (void), run_version())
#define X(name, NAME, shape, types, args, help) DEFINE_##shape(name)
#include "udf_list.h"
#undef X

/* Fill a length-prefixed string operand; the text must fit buffer and 255 units. */
static int set_text(XLOPER12 *op, XCHAR *buffer, const char *text) {
  size_t length = strlen(text);
  if (length > 255U || length + 1U >= STR_CAP) {
    return 0;
  }
  buffer[0] = (XCHAR)length;
  for (size_t i = 0; i < length; i++) {
    buffer[i + 1U] = (XCHAR)(unsigned char)text[i];
  }
  op->xltype = xltypeStr;
  op->val.str = buffer;
  return 1;
}

static int register_row(const XLOPER12 *dll, const char *proc, const char *types, const char *name,
                        const char *args, const char *help) {
  enum { fixed = 10 };
  static XCHAR buffers[fixed][STR_CAP];
  XLOPER12 operands[fixed];
  XLOPER12 *pointers[fixed];
  XLOPER12 reply;
  memset(operands, 0, sizeof operands);
  memset(&reply, 0, sizeof reply);
  operands[0] = *dll;
  int ok = set_text(&operands[1], buffers[1], proc) && set_text(&operands[2], buffers[2], types) &&
           set_text(&operands[3], buffers[3], name) && set_text(&operands[4], buffers[4], args) &&
           set_text(&operands[6], buffers[6], CATEGORY) &&
           set_text(&operands[9], buffers[9], help);
  operands[5].xltype = xltypeNum;
  operands[5].val.num = 1.0;
  operands[7].xltype = xltypeMissing;
  operands[8].xltype = xltypeMissing;
  if (!ok) {
    return 0;
  }
  for (int i = 0; i < fixed; i++) {
    pointers[i] = &operands[i];
  }
  int code = excel12v(xlfRegister, fixed, pointers, &reply);
  XLOPER12 *freed = &reply;
  (void)excel12v(xlFree, 1, &freed, NULL);
  return code == xlretSuccess;
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);

XLL_EXPORT int xlAutoOpen(void) {
  XLOPER12 dll;
  memset(&dll, 0, sizeof dll);
  if (excel12v(xlGetName, 0, NULL, &dll) != xlretSuccess) {
    return 0;
  }
  int ok = 1;
#define X(name, NAME, shape, types, args, help) \
  ok &= register_row(&dll, "xll_" #name, types, "SEQUENCES." #NAME, args, help);
#include "udf_list.h"
#undef X
  XLOPER12 *freed = &dll;
  (void)excel12v(xlFree, 1, &freed, NULL);
  return ok;
}

XLL_EXPORT int xlAutoClose(void) { return 1; }

XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action) {
  static XCHAR title[STR_CAP];
  static XLOPER12 info;
  (void)action;
  if (!set_text(&info, title, "ricemath sequences")) {
    return set_err(xlerrValue);
  }
  return &info;
}
