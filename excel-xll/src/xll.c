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
