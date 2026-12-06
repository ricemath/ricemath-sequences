#ifndef RM_XLL_REPLAY_C
#define RM_XLL_REPLAY_C
/* Replay of the native fixture results (R lines) through the UDFs of the loaded XLL.
 * Included by harness.c, so one object holds both. Slot codecs of the results file:
 * N is a numeric double, U is the bits of a u64, H is two u64 words of a u128. */
#include <stdlib.h>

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

#endif
