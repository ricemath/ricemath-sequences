/* Console harness: a fake Excel host (MdCallBack12) that loads the XLL under wine. */
#include <windows.h>

#include <stdio.h>
#include <stdlib.h>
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
      check_error(udf(-1.0), #name " invalid"); \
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
      check_value(udf(3.0, 10.0), expect_kn_u64(rm_sequences_##name, 3U, 10U), #name " valid"); \
      check_error(udf(3.0, -1.0), #name " invalid"); \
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
    /* Named on docs/excel-xll.md: a wide result or a caller work buffer has no UDF form. */
    static const char *const not_offered[] = {
        "motzkin_u128", "schroeder_large_u128", "schroeder_small_u128", "zigzag", "zigzag_u128",
        "zigzag_work_len", "bernoulli", "genocchi", "prime_count", "prime_count_work_len",
        "is_prime_u128", "factor", "factor_u128", "radical", "abc_quality"};
    for (size_t i = 0; i < sizeof not_offered / sizeof not_offered[0]; i++) {
      found |= strcmp(proc + 4, not_offered[i]) == 0;
    }
    char message[TEXT_CAP + 32U];
    (void)snprintf(message, sizeof message, "export without a UDF row: %s", proc + 4);
    check(found, message);
    seen++;
  }
  (void)fclose(header);
  check(seen > 0, "the header lists exports");
}

/* Replay of the native fixture results (R lines) through the UDFs of the loaded XLL.
 * Slot codecs of the results file:
 * N is a numeric double, U is the bits of a u64, H is two u64 words of a u128. */

#define REPLAY_LINE 32768U
#define REPLAY_FIELDS 12U
#define REPLAY_SLOTS 8U
#define REPLAY_SHOWN 10
#define REPLAY_EXACT 9007199254740992.0 /* 2^53: every smaller integer is a double */

typedef struct {
  const char *name;
  const char *args; /* one codec letter per scalar argument */
  char result;      /* U, N, F (found, then u64 bits) or G (found, then number) */
} ReplaySpec;

/* Scalar UDFs; the slice UDFs are counted as skipped, not failed. */
static const ReplaySpec k_specs[] = {
    {"totient", "U", 'U'},          {"mobius", "U", 'N'},
    {"divisor_count", "U", 'U'},    {"divisor_sigma", "NU", 'U'},
    {"omega", "U", 'N'},            {"big_omega", "U", 'N'},
    {"binomial", "UU", 'U'},        {"catalan", "N", 'U'},
    {"bell", "N", 'U'},             {"stirling2", "NN", 'U'},
    {"motzkin", "N", 'U'},        {"schroeder_large", "N", 'U'},
    {"schroeder_small", "N", 'U'},
    {"stirling1", "NN", 'U'},       {"factorial", "N", 'U'},
    {"double_factorial", "N", 'U'}, {"subfactorial", "N", 'U'},
    {"polygonal", "NU", 'U'},       {"pyramidal", "NU", 'U'},
    {"polygonal_index", "NU", 'F'}, {"fibonacci", "N", 'U'},
    {"lucas", "N", 'U'},            {"fibonacci_index", "H", 'G'},
    {"is_prime", "U", 'N'},         {"next_prime", "U", 'U'},
    {"prev_prime", "U", 'U'},       {"nth_prime", "N", 'U'},
};

typedef struct {
  unsigned lines;
  unsigned replayed;
  unsigned unregistered;
  unsigned slices;
  unsigned inexact;
  int differences;
} ReplayCount;

static void replay_difference(ReplayCount *count, const char *name, const char *case_id,
                              const char *why) {
  if (count->differences < REPLAY_SHOWN) {
    printf("replay difference: %s case %s: %s\n", name, case_id, why);
  }
  count->differences++;
}

static size_t replay_split(char *line, char **fields) {
  size_t n = 0;
  char *cursor = line;
  while (n < REPLAY_FIELDS) {
    fields[n++] = cursor;
    char *tab = strchr(cursor, '\t');
    if (tab == NULL) {
      break;
    }
    *tab = '\0';
    cursor = tab + 1;
  }
  return n;
}

/* Comma separated 16-digit hex words; "-" is none. Returns the count or -1. */
static int replay_slots(const char *text, double *slots) {
  if (strcmp(text, "-") == 0) {
    return 0;
  }
  int n = 0;
  const char *cursor = text;
  for (;;) {
    char *end = NULL;
    uint64_t bits = strtoull(cursor, &end, 16);
    if (end - cursor != 16 || n >= (int)REPLAY_SLOTS) {
      return -1;
    }
    memcpy(&slots[n++], &bits, sizeof bits);
    if (*end == '\0') {
      return n;
    }
    if (*end != ',') {
      return -1;
    }
    cursor = end + 1;
  }
}

static uint64_t replay_word(double slot) {
  uint64_t bits = 0;
  memcpy(&bits, &slot, sizeof bits);
  return bits;
}

/* The u64 in a slot as a double argument; false when a double cannot hold it. */
static int replay_exact(uint64_t bits, double *out) {
  *out = (double)bits;
  return *out < REPLAY_EXACT;
}

static int replay_args(const ReplaySpec *spec, const double *slots, int count, double *args,
                       int *inexact) {
  int used = 0;
  size_t n = strlen(spec->args);
  for (size_t i = 0; i < n; i++) {
    char codec = spec->args[i];
    if (used >= count) {
      return 0;
    }
    if (codec == 'N') {
      args[i] = slots[used++];
      continue;
    }
    uint64_t low = replay_word(slots[used++]);
    uint64_t high = 0;
    if (codec == 'H') {
      if (used >= count) {
        return 0;
      }
      high = replay_word(slots[used++]);
    }
    if (high != 0 || !replay_exact(low, &args[i])) {
      *inexact = 1;
    }
  }
  return used == count;
}

static XLOPER12 *replay_call(const ReplaySpec *spec, void *udf, const double *args) {
  if (strlen(spec->args) == 1U) {
    XLOPER12 *(*udf1)(double) = NULL;
    memcpy((void *)&udf1, (const void *)&udf, sizeof udf);
    return udf1(args[0]);
  }
  XLOPER12 *(*udf2)(double, double) = NULL;
  memcpy((void *)&udf2, (const void *)&udf, sizeof udf);
  return udf2(args[0], args[1]);
}

/* The mapped Excel error for a status; a found flag of zero is "no value". */
static int32_t replay_error(long status, int none) {
  long kind = status & 255;
  return (none || kind == RM_SEQUENCES_INVALID_INPUT || kind == RM_SEQUENCES_NO_VALUE)
             ? xlerrNum
             : xlerrValue;
}

static void replay_compare(const ReplaySpec *spec, char **fields, ReplayCount *count,
                           const XLOPER12 *got, const double *want, int out_count) {
  long status = strtol(fields[7], NULL, 10);
  int found = spec->result == 'F' || spec->result == 'G';
  int none = status == 0 && found && out_count == 1 && want[0] == 0.0;
  if (status != 0 || none) {
    if (got == NULL || got->xltype != xltypeErr || got->val.err != replay_error(status, none)) {
      replay_difference(count, spec->name, fields[4], "expected the mapped error");
    }
    return;
  }
  double value = want[0];
  if (spec->result == 'U') {
    value = (double)replay_word(want[0]);
  } else if (found) {
    value = spec->result == 'F' ? (double)replay_word(want[1]) : want[1];
  }
  if (got == NULL || got->xltype != xltypeNum || replay_word(got->val.num) != replay_word(value)) {
    replay_difference(count, spec->name, fields[4], "result bits differ");
  }
}

static void replay_row(const ReplaySpec *spec, char **fields, ReplayCount *count, void *udf) {
  double slots[REPLAY_SLOTS] = {0};
  double want[REPLAY_SLOTS] = {0};
  double args[2] = {0.0, 0.0};
  int inexact = 0;
  int in_count = replay_slots(fields[5], slots);
  int out_count = in_count < 0 ? -1 : replay_slots(fields[6], want);
  if (out_count < 0 || !replay_args(spec, slots, in_count, args, &inexact)) {
    replay_difference(count, spec->name, fields[4], "malformed record");
    return;
  }
  if (inexact) {
    count->inexact++;
    return;
  }
  const XLOPER12 *got = replay_call(spec, udf, args);
  count->replayed++;
  replay_compare(spec, fields, count, got, want, out_count);
}

static void replay_line(HMODULE xll, char *line, ReplayCount *count) {
  char *fields[REPLAY_FIELDS];
  if (replay_split(line, fields) < 9U || strcmp(fields[0], "R") != 0 ||
      strcmp(fields[1], "f64") != 0) {
    replay_difference(count, "line", "-", "not an R record");
    return;
  }
  count->lines++;
  const ReplaySpec *spec = NULL;
  for (size_t i = 0; i < sizeof k_specs / sizeof k_specs[0]; i++) {
    if (strcmp(k_specs[i].name, fields[3]) == 0) {
      spec = &k_specs[i];
    }
  }
  char proc[TEXT_CAP];
  (void)snprintf(proc, sizeof proc, "xll_%s", fields[3]);
  FARPROC address = GetProcAddress(xll, proc);
  if (address == NULL) {
    count->unregistered++;
  } else if (spec == NULL) {
    count->slices++;
  } else {
    void *udf = NULL;
    memcpy((void *)&udf, (const void *)&address, sizeof udf);
    replay_row(spec, fields, count, udf);
  }
}

/* Returns the number of differences; a missing results file counts as one. */
static int replay_results(HMODULE xll, const char *path) {
  FILE *file = fopen(path, "r");
  if (file == NULL) {
    printf("FAIL: results file %s is missing\n", path);
    return 1;
  }
  ReplayCount count = {0, 0, 0, 0, 0, 0};
  long end = -1;
  char line[REPLAY_LINE];
  while (fgets(line, (int)sizeof line, file) != NULL) {
    if (strchr(line, '\n') == NULL && !feof(file)) {
      replay_difference(&count, "line", "-", "record exceeds the line buffer");
      break;
    }
    size_t stop = strcspn(line, "\r\n");
    line[stop % sizeof line] = '\0';
    if (strncmp(line, "END ", 4) == 0) {
      end = strtol(line + 4, NULL, 10);
    } else {
      replay_line(xll, line, &count);
    }
  }
  if (ferror(file)) {
    replay_difference(&count, "file", "-", "results read failed");
  }
  (void)fclose(file);
  if (end != (long)count.lines) {
    replay_difference(&count, "END", "-", "the END count differs from the R lines");
  }
  printf("replay: %u R lines, %u replayed, %u not registered, %u slice rows skipped, "
         "%u too large for a double, %d differences\n",
         count.lines, count.replayed, count.unregistered, count.slices, count.inexact,
         count.differences);
  return count.differences;
}


#include "language_gaps.h"

int docs_check(HMODULE xll);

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
  check_gap_exports(xll);
  check_registration(argv[3]);
#define X(name, NAME, shape, types, args, help) check_##name(xll);
#include "udf_list.h"
#undef X
  g_failures += replay_results(xll, argv[2]);
  g_failures += docs_check(xll);
  printf("harness: %u rows registered, %d failures\n", (unsigned)g_count, g_failures);
  return g_failures == 0 ? 0 : 1;
}
