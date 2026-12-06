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

static void check_registration(void) {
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
  for (size_t i = 0; i < rows && i < g_count && i < MAX_ROWS; i++) {
    check(strcmp(g_rows[i].proc, procs[i]) == 0, "procedure name");
    check(strcmp(g_rows[i].types, types[i]) == 0, "type text");
    check(strcmp(g_rows[i].name, names[i]) == 0, "Excel name");
  }
}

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
  check_registration();
#define X(name, NAME, shape, types, args, help) CALL_##shape(name, xll)
#include "udf_list.h"
#undef X
  printf("harness: %u rows registered, %d failures\n", (unsigned)g_count, g_failures);
  return g_failures == 0 ? 0 : 1;
}
