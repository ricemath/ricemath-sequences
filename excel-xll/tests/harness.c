/* Console harness: a fake Excel host (MdCallBack12) that loads the XLL under wine. */
#include <windows.h>

#include <stdio.h>
#include <string.h>

#include "ricemath_sequences.h"
#include "xll_abi.h"

#define MAX_ROWS 64U
#define TEXT_CAP 256U

typedef struct {
  char proc[TEXT_CAP];
  char types[TEXT_CAP];
  char name[TEXT_CAP];
} Row;

static Row g_rows[MAX_ROWS];
static size_t g_count = 0;
static int g_failures = 0;
static XCHAR g_dll_name[16] = {11, 'h', 'a', 'r', 'n', 'e', 's', 's', '.', 'x', 'l', 'l'};

static void check(int condition, const char *what) {
  if (!condition) {
    printf("FAIL: %s\n", what);
    g_failures++;
  }
}

static void narrow(const XLOPER12 *op, char *out) {
  out[0] = '\0';
  if (op->xltype != xltypeStr || op->val.str == NULL) {
    return;
  }
  size_t length = (size_t)op->val.str[0];
  if (length >= TEXT_CAP) {
    length = TEXT_CAP - 1U;
  }
  for (size_t i = 0; i < length; i++) {
    out[i] = (char)op->val.str[i + 1U];
  }
  out[length] = '\0';
}

__declspec(dllexport) int MdCallBack12(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *result);

__declspec(dllexport) int MdCallBack12(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *result) {
  if (xlfn == xlfRegister && coper >= 10) {
    if (g_count < MAX_ROWS) {
      narrow(opers[1], g_rows[g_count].proc);
      narrow(opers[2], g_rows[g_count].types);
      narrow(opers[3], g_rows[g_count].name);
    }
    g_count++;
    result->xltype = xltypeNum;
    result->val.num = (double)g_count;
    return xlretSuccess;
  }
  if (xlfn == xlGetName) {
    result->xltype = xltypeStr;
    result->val.str = g_dll_name;
    return xlretSuccess;
  }
  if (xlfn == xlCoerce && coper >= 1) {
    *result = *opers[0];
    return xlretSuccess;
  }
  return xlfn == xlFree ? xlretSuccess : 1;
}

typedef XLOPER12 *(*Udf1)(double);
typedef XLOPER12 *(*Udf2)(double, double);


static int same_bits(double a, double b) {
  uint64_t x = 0;
  uint64_t y = 0;
  memcpy(&x, &a, sizeof x);
  memcpy(&y, &b, sizeof y);
  return x == y;
}

static void check_value(const XLOPER12 *got, double want, const char *name) {
  check(got != NULL && got->xltype == xltypeNum && same_bits(got->val.num, want), name);
}

static void check_error(const XLOPER12 *got, const char *name) {
  check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum, name);
}

/* Store the exported function in *slot (a function pointer); true when found. */
static int load_proc(HMODULE xll, const char *name, void *slot) {
  FARPROC address = GetProcAddress(xll, name);
  check(address != NULL, name);
  if (address == NULL) {
    return 0;
  }
  memcpy(slot, (const void *)&address, sizeof address);
  return 1;
}

/* The expected bits come from the C function linked into the harness. */
static double expect_n_u64(int32_t (*fn)(uint64_t, uint64_t *, RmSequencesErrorDetail *),
                           uint64_t n) {
  uint64_t out = 0;
  check(fn(n, &out, NULL) == RM_SEQUENCES_OK, "C function succeeds");
  return (double)out;
}

static double expect_n_i8(int32_t (*fn)(uint64_t, int8_t *, RmSequencesErrorDetail *), uint64_t n) {
  int8_t out = 0;
  check(fn(n, &out, NULL) == RM_SEQUENCES_OK, "C function succeeds");
  return (double)out;
}

static double expect_kn_u64(int32_t (*fn)(uint32_t, uint64_t, uint64_t *, RmSequencesErrorDetail *),
                            uint32_t k, uint64_t n) {
  uint64_t out = 0;
  check(fn(k, n, &out, NULL) == RM_SEQUENCES_OK, "C function succeeds");
  return (double)out;
}

#define CALL_N_U64(name, xll) \
  do { \
    Udf1 udf = NULL; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check_value(udf(360.0), expect_n_u64(rm_sequences_##name, 360U), #name " valid"); \
      check_error(udf(0.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_N_I8(name, xll) \
  do { \
    Udf1 udf = NULL; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check_value(udf(30.0), expect_n_i8(rm_sequences_##name, 30U), #name " valid"); \
      check_error(udf(0.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_KN_U64(name, xll) \
  do { \
    Udf2 udf = NULL; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check_value(udf(1.0, 360.0), expect_kn_u64(rm_sequences_##name, 1U, 360U), #name " valid"); \
      check_error(udf(1.0, 0.0), #name " invalid"); \
    } \
  } while (0);

typedef XLOPER12 *(*UdfQB)(XLOPER12 *, double);
typedef XLOPER12 *(*UdfQBB)(XLOPER12 *, double, double);
typedef XLOPER12 *(*UdfQBBB)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(*UdfQQBB)(XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(*UdfQQBBB)(XLOPER12 *, XLOPER12 *, double, double, double);
typedef rm_sequences_i128 I128;

/* A one-row array operand over the cells, as Excel passes a range for the type Q. */
static void make_row(XLOPER12 *op, XLOPER12 *cells, const double *values, int32_t count) {
  memset(op, 0, sizeof *op);
  for (int32_t i = 0; i < count; i++) {
    cells[i].val.num = values[i];
    cells[i].xltype = xltypeNum;
  }
  op->xltype = xltypeMulti;
  op->val.array.lparray = cells;
  op->val.array.rows = 1;
  op->val.array.columns = count;
}

static void check_row(const XLOPER12 *got, const double *want, int32_t count, const char *name) {
  int ok = got != NULL && got->xltype == xltypeMulti && got->val.array.rows == 1 &&
           got->val.array.columns == count;
  for (int32_t i = 0; ok && i < count; i++) {
    const XLOPER12 *cell = &got->val.array.lparray[i];
    ok = cell->xltype == xltypeNum && same_bits(cell->val.num, want[i]);
  }
  check(ok, name);
}

#define CALL_N_U32(name, xll) \
  do { \
    Udf1 udf = NULL; \
    uint32_t out = 0; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(360U, &out, NULL) == RM_SEQUENCES_OK, "C function succeeds"); \
      check_value(udf(360.0), (double)out, #name " valid"); \
      check_error(udf(-1.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_N_BOOL(name, xll) \
  do { \
    Udf1 udf = NULL; \
    int32_t out = 0; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(97U, &out, NULL) == RM_SEQUENCES_OK, "C function succeeds"); \
      check_value(udf(97.0), (double)out, #name " valid"); \
      check_error(udf(-1.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_N32_U64(name, xll) \
  do { \
    Udf1 udf = NULL; \
    uint64_t out = 0; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(10U, &out, NULL) == RM_SEQUENCES_OK, "C function succeeds"); \
      check_value(udf(10.0), (double)out, #name " valid"); \
      check_error(udf(-1.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_NN_U64(name, xll) \
  do { \
    Udf2 udf = NULL; \
    uint64_t out = 0; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(10U, 3U, &out, NULL) == RM_SEQUENCES_OK, "C function succeeds"); \
      check_value(udf(10.0, 3.0), (double)out, #name " valid"); \
      check_error(udf(10.0, -1.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_KK_U64(name, xll) CALL_NN_U64(name, xll)
#define CALL_KN_FOUND(name, xll) \
  do { \
    Udf2 udf = NULL; \
    uint64_t out = 0; \
    int32_t found = 0; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(5U, 12U, &out, &found, NULL) == RM_SEQUENCES_OK && found == 1, \
            "C function finds"); \
      check_value(udf(5.0, 12.0), (double)out, #name " valid"); \
      check_error(udf(5.0, 13.0), #name " not found"); \
      check_error(udf(5.0, -1.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_N128_FOUND(name, xll) \
  do { \
    Udf1 udf = NULL; \
    uint32_t out = 0; \
    int32_t found = 0; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(13U, &out, &found, NULL) == RM_SEQUENCES_OK && found == 1, \
            "C function finds"); \
      check_value(udf(13.0), (double)out, #name " valid"); \
      check_error(udf(4.0), #name " not found"); \
      check_error(udf(-1.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_OUT_U64(name, xll) \
  do { \
    Udf1 udf = NULL; \
    uint64_t out[10] = {0}; \
    double want[10] = {0}; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(out, 10U, NULL) == RM_SEQUENCES_OK, "C function succeeds"); \
      for (size_t i = 0; i < 10U; i++) { \
        want[i] = (double)out[i]; \
      } \
      check_row(udf(10.0), want, 10, #name " valid"); \
      check_error(udf(-1.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_AO_I128(name, xll) \
  do { \
    UdfQB udf = NULL; \
    const double a[4] = {1.0, 2.0, 3.0, 4.0}; \
    const I128 in[4] = {1, 2, 3, 4}; \
    I128 out[4] = {0}; \
    double want[4] = {0}; \
    XLOPER12 op; \
    XLOPER12 cells[4]; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(in, 4U, out, 4U, NULL) == RM_SEQUENCES_OK, "C function succeeds"); \
      for (size_t i = 0; i < 4U; i++) { \
        want[i] = (double)out[i]; \
      } \
      make_row(&op, cells, a, 4); \
      check_row(udf(&op, 4.0), want, 4, #name " valid"); \
      check_error(udf(&op, -1.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_AOW_I128(name, xll) \
  do { \
    UdfQBB udf = NULL; \
    const double a[4] = {1.0, 2.0, 3.0, 4.0}; \
    const I128 in[4] = {1, 2, 3, 4}; \
    I128 out[4] = {0}; \
    I128 work[4] = {0}; \
    double want[4] = {0}; \
    XLOPER12 op; \
    XLOPER12 cells[4]; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(in, 4U, out, 4U, work, 4U, NULL) == RM_SEQUENCES_OK, \
            "C function succeeds"); \
      for (size_t i = 0; i < 4U; i++) { \
        want[i] = (double)out[i]; \
      } \
      make_row(&op, cells, a, 4); \
      check_row(udf(&op, 4.0, 4.0), want, 4, #name " valid"); \
      check_error(udf(&op, -1.0, 4.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_BM(name, xll) \
  do { \
    UdfQBBB udf = NULL; \
    const double a[6] = {0.0, 1.0, 1.0, 2.0, 3.0, 5.0}; \
    const uint64_t in[6] = {0, 1, 1, 2, 3, 5}; \
    uint64_t out[6] = {0}; \
    uint64_t work[32] = {0}; \
    double want[6] = {0}; \
    size_t written = 0; \
    XLOPER12 op; \
    XLOPER12 cells[6]; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(in, 6U, 101U, out, 6U, work, 32U, &written, NULL) == \
                RM_SEQUENCES_OK, \
            "C function succeeds"); \
      for (size_t i = 0; i < written && i < 6U; i++) { \
        want[i] = (double)out[i]; \
      } \
      make_row(&op, cells, a, 6); \
      check_row(udf(&op, 101.0, 6.0, 32.0), want, (int32_t)written, #name " valid"); \
      check_error(udf(&op, 101.0, -1.0, 32.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_GUESS(name, xll) \
  do { \
    UdfQBB udf = NULL; \
    const double a[8] = {1.0, 1.0, 2.0, 3.0, 5.0, 8.0, 13.0, 21.0}; \
    const I128 in[8] = {1, 1, 2, 3, 5, 8, 13, 21}; \
    I128 out[8] = {0}; \
    uint64_t work[64] = {0}; \
    double want[8] = {0}; \
    size_t written = 0; \
    int32_t found = 0; \
    XLOPER12 op; \
    XLOPER12 cells[8]; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(in, 8U, out, 8U, work, 64U, &written, &found, NULL) == \
                    RM_SEQUENCES_OK && \
                found == 1, \
            "C function finds"); \
      for (size_t i = 0; i < written && i < 8U; i++) { \
        want[i] = (double)out[i]; \
      } \
      make_row(&op, cells, a, 8); \
      check_row(udf(&op, 8.0, 64.0), want, (int32_t)written, #name " valid"); \
      check_error(udf(&op, -1.0, 64.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_LRN(name, xll) \
  do { \
    UdfQQBB udf = NULL; \
    const double c[2] = {1.0, 1.0}; \
    const double s[2] = {0.0, 1.0}; \
    const I128 ci[2] = {1, 1}; \
    const I128 si[2] = {0, 1}; \
    I128 work[16] = {0}; \
    I128 out = 0; \
    XLOPER12 coeffs; \
    XLOPER12 init; \
    XLOPER12 cells[4]; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(ci, 2U, si, 2U, 10U, work, 16U, &out, NULL) == RM_SEQUENCES_OK, \
            "C function succeeds"); \
      make_row(&coeffs, cells, c, 2); \
      make_row(&init, &cells[2], s, 2); \
      check_value(udf(&coeffs, &init, 10.0, 16.0), (double)out, #name " valid"); \
      check_error(udf(&coeffs, &init, -1.0, 16.0), #name " invalid"); \
    } \
  } while (0);
#define CALL_LRNM(name, xll) \
  do { \
    UdfQQBBB udf = NULL; \
    const double c[2] = {1.0, 1.0}; \
    const double s[2] = {0.0, 1.0}; \
    const uint64_t ci[2] = {1, 1}; \
    const uint64_t si[2] = {0, 1}; \
    uint64_t work[16] = {0}; \
    uint64_t out = 0; \
    XLOPER12 coeffs; \
    XLOPER12 init; \
    XLOPER12 cells[4]; \
    if (load_proc(xll, "xll_" #name, (void *)&udf)) { \
      check(rm_sequences_##name(ci, 2U, si, 2U, 10U, 101U, work, 16U, &out, NULL) == \
                RM_SEQUENCES_OK, \
            "C function succeeds"); \
      make_row(&coeffs, cells, c, 2); \
      make_row(&init, &cells[2], s, 2); \
      check_value(udf(&coeffs, &init, 10.0, 101.0, 16.0), (double)out, #name " valid"); \
      check_error(udf(&coeffs, &init, -1.0, 101.0, 16.0), #name " invalid"); \
    } \
  } while (0);

/* Every export of the header (no callback) needs a UDF row; a missing one is named. */
static void check_exports(const char *dir, const char *const *procs, size_t rows) {
  char path[TEXT_CAP];
  (void)snprintf(path, sizeof path, "%s/../../capi/include/ricemath_sequences.h", dir);
  FILE *header = fopen(path, "r");
  check(header != NULL, "header of the C exports can be read");
  if (header == NULL) {
    return;
  }
  char line[1024];
  size_t seen = 0;
  while (fgets(line, (int)sizeof line, header) != NULL) {
    static const char prefix[] = "int32_t rm_sequences_";
    if (strncmp(line, prefix, sizeof prefix - 1U) != 0) {
      continue;
    }
    char proc[TEXT_CAP] = "xll_";
    size_t length = strcspn(line + sizeof prefix - 1U, "(");
    if (length >= TEXT_CAP - 5U || strncmp(line + sizeof prefix - 1U, "error_kind", 10U) == 0) {
      continue;
    }
    memcpy(proc + 4, line + sizeof prefix - 1U, length);
    proc[4U + length] = '\0';
    int found = 0;
    for (size_t i = 0; i < rows; i++) {
      found |= strcmp(procs[i], proc) == 0;
    }
    char message[TEXT_CAP + 32U];
    (void)snprintf(message, sizeof message, "export without a UDF row: %s", proc + 4);
    check(found, message);
    seen++;
  }
  (void)fclose(header);
  check(seen > 0, "the header lists exports");
}

/* The gate builds one translation unit; select its replay implementation explicitly. */
#define XLL_REPLAY_SOURCE "replay.c"
#include XLL_REPLAY_SOURCE
#undef XLL_REPLAY_SOURCE

static void check_registration(const char *dir) {
  static const char *const procs[] = {
#define X(name, NAME, shape, types, args, help) "xll_" #name,
#include "udf_list.h"
#undef X
  };
  static const char *const types[] = {
#define X(name, NAME, shape, types, args, help) types,
#include "udf_list.h"
#undef X
  };
  static const char *const names[] = {
#define X(name, NAME, shape, types, args, help) "SEQUENCES." #NAME,
#include "udf_list.h"
#undef X
  };
  size_t rows = sizeof procs / sizeof procs[0];
  check(g_count == rows, "each row registered once");
  check_exports(dir, procs, rows);
  for (size_t i = 0; i < rows && i < g_count && i < MAX_ROWS; i++) {
    check(strcmp(g_rows[i].proc, procs[i]) == 0, "procedure name");
    check(strcmp(g_rows[i].types, types[i]) == 0, "type text");
    check(strcmp(g_rows[i].name, names[i]) == 0, "Excel name");
  }
}

/* Keep each generated UDF check independent, including its branches and loops. */
#define X(name, NAME, shape, types, args, help) \
  static void check_##name(HMODULE xll) { CALL_##shape(name, xll) }
#include "udf_list.h"
#undef X

int main(int argc, char **argv) {
  if (argc < 4) {
    printf("usage: harness xll fixture_results.tsv fixtures_dir\n");
    return 2;
  }
  wchar_t path[MAX_PATH];
  check(MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) > 0, "path");
  HMODULE xll = LoadLibraryW(path);
  check(xll != NULL, "LoadLibraryW");
  if (xll == NULL) {
    return 1;
  }
  int (*open_proc)(void) = NULL;
  check(load_proc(xll, "xlAutoOpen", (void *)&open_proc) && open_proc() == 1, "xlAutoOpen");
  check_registration(argv[3]);
#define X(name, NAME, shape, types, args, help) check_##name(xll);
#include "udf_list.h"
#undef X
  g_failures += replay_results(xll, argv[2]);
  printf("harness: %u rows registered, %d failures\n", (unsigned)g_count, g_failures);
  return g_failures == 0 ? 0 : 1;
}
