/* Given the requested scalar APIs, check their exports before fixture replay.
 * Included by the harness to reuse the fake host and its assertion helpers. */
static void check_gap_exports(HMODULE xll) {
  static const char *const names[] = {
      "xll_radical", "xll_abc_quality", "xll_version", "xll_zigzag",
      "xll_zigzag_work_len", "xll_prime_count", "xll_prime_count_work_len"};
  for (size_t i = 0; i < sizeof names / sizeof names[0]; i++) {
    FARPROC proc = GetProcAddress(xll, names[i]);
    check(proc != NULL, names[i]);
  }
}

typedef XLOPER12 *(*GapUdf3)(double, double, double);
typedef XLOPER12 *(*GapUdf0)(void);

static void check_gap_length(HMODULE xll, const char *name, int zigzag) {
  Udf1 udf = NULL;
  size_t out = 0;
  if (!load_proc(xll, name, (void *)&udf)) {
    return;
  }
  int32_t status = zigzag != 0 ? rm_sequences_zigzag_work_len(27U, &out, NULL)
                               : rm_sequences_prime_count_work_len(1234567U, &out, NULL);
  check(status == RM_SEQUENCES_OK, "work length C call");
  check_value(udf(zigzag != 0 ? 27.0 : 1234567.0), (double)out, name);
  check_error(udf(-1.0), "negative work length input");
  check_error(udf(0.5), "fractional work length input");
  check_error(udf(18446744073709551616.0), "out-of-range work length input");
}

static void check_gap_work(HMODULE xll, const char *name, int zigzag) {
  Udf2 udf = NULL;
  if (!load_proc(xll, name, (void *)&udf)) {
    return;
  }
  uint64_t out = 0;
  uint64_t work[128] = {0};
  rm_sequences_u128 wide[128] = {0};
  int32_t status = zigzag != 0 ? rm_sequences_zigzag(10U, wide, 128U, &out, NULL)
                               : rm_sequences_prime_count(100U, work, 128U, &out, NULL);
  double arg = zigzag != 0 ? 10.0 : 100.0;
  check(status == RM_SEQUENCES_OK, "work C call");
  check_value(udf(arg, 128.0), (double)out, name);
  check_error(udf(arg, 0.0), "short work buffer");
  check_error(udf(arg, -1.0), "negative work buffer");
  check_error(udf(arg, 129.0), "oversize work buffer");
  check_error(udf(arg, 0.5), "fractional work buffer");
  check_error(udf(-1.0, 128.0), "negative sequence input");
  check_error(udf(0.5, 128.0), "fractional sequence input");
  check_error(udf(18446744073709551616.0, 128.0), "sequence input outside u64");
  if (zigzag != 0) {
    const XLOPER12 *got = udf(25.0, 128.0);
    check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrValue,
          "zigzag overflow maps to VALUE");
    check_error(udf(4294967296.0, 128.0), "zigzag input outside u32");
  }
}

static void check_gap_abc(HMODULE xll) {
  GapUdf3 udf = NULL;
  double out = 0.0;
  if (!load_proc(xll, "xll_abc_quality", (void *)&udf)) {
    return;
  }
  check(rm_sequences_abc_quality(1U, 8U, 9U, &out, NULL) == RM_SEQUENCES_OK, "ABC C call");
  check_value(udf(1.0, 8.0, 9.0), out, "ABC valid");
  check_error(udf(1.0, 8.0, 10.0), "ABC sum mismatch");
  check_error(udf(2.0, 8.0, 10.0), "ABC non-coprime");
  check_error(udf(-1.0, 8.0, 9.0), "ABC negative a");
  check_error(udf(1.0, -1.0, 9.0), "ABC negative b");
  check_error(udf(1.0, 8.0, -1.0), "ABC negative c");
  check_error(udf(1.0, 8.5, 9.0), "ABC fractional input");
}

static void check_gap_version(HMODULE xll) {
  GapUdf0 udf = NULL;
  if (load_proc(xll, "xll_version", (void *)&udf)) {
    char text[TEXT_CAP];
    narrow(udf(), text);
    check(text[0] != '\0' && strcmp(text, rm_sequences_version()) == 0, "version text");
  }
}

#define CALL_ZIGZAG(name, xll) check_gap_work(xll, "xll_" #name, 1);
#define CALL_PRIME_COUNT(name, xll) check_gap_work(xll, "xll_" #name, 0);
#define CALL_ZIGZAG_LEN(name, xll) check_gap_length(xll, "xll_" #name, 1);
#define CALL_PRIME_COUNT_LEN(name, xll) check_gap_length(xll, "xll_" #name, 0);
#define CALL_ABC(name, xll) check_gap_abc(xll);
#define CALL_VERSION(name, xll) check_gap_version(xll);

/* The plain API data stores exact inputs as Rust expressions. These selected
 * arguments are the same expressions evaluated in C; expected values are read. */
static void replay_gap_plain(HMODULE xll) {
  FILE *file = fopen("tests/data/plain_api.tsv", "r");
  check(file != NULL, "plain API data exists");
  if (file == NULL) {
    return;
  }
  Udf1 radical = NULL;
  GapUdf3 abc = NULL;
  Udf1 zigzag_len = NULL;
  Udf1 prime_len = NULL;
  if (!load_proc(xll, "xll_radical", (void *)&radical) ||
      !load_proc(xll, "xll_abc_quality", (void *)&abc) ||
      !load_proc(xll, "xll_zigzag_work_len", (void *)&zigzag_len) ||
      !load_proc(xll, "xll_prime_count_work_len", (void *)&prime_len)) {
    (void)fclose(file);
    return;
  }
  char line[4096];
  unsigned rows = 0;
  while (fgets(line, (int)sizeof line, file) != NULL) {
    const char *value = strchr(line, '\t');
    if (value == NULL) {
      continue;
    }
    value++;
    double want = strtod(strncmp(value, "Ok(", 3U) == 0 ? value + 3 : value, NULL);
    const XLOPER12 *got = NULL;
    if (strncmp(line, "radical(735_134_400)", sizeof "radical(735_134_400)" - 1U) == 0) {
      got = radical(735134400.0);
    } else if (strncmp(line, "radical(999_999_937 * 4)", sizeof "radical(999_999_937 * 4)" - 1U) == 0) {
      got = radical(999999937.0 * 4.0);
    } else if (strncmp(line, "abc_quality(2,", sizeof "abc_quality(2," - 1U) == 0) {
      got = abc(2.0, 59049.0 * 109.0, 23.0 * 23.0 * 23.0 * 23.0 * 23.0);
    } else if (strncmp(line, "abc_quality(3,", sizeof "abc_quality(3," - 1U) == 0) {
      got = abc(3.0, 125.0, 128.0);
    } else if (strncmp(line, "abc_quality(1,", sizeof "abc_quality(1," - 1U) == 0) {
      got = abc(1.0, 8.0, 9.0);
    } else if (strncmp(line, "zigzag_work_len(27)", sizeof "zigzag_work_len(27)" - 1U) == 0) {
      got = zigzag_len(27.0);
    } else if (strncmp(line, "prime_count_work_len(1_234_567)", sizeof "prime_count_work_len(1_234_567)" - 1U) == 0) {
      got = prime_len(1234567.0);
    } else {
      continue;
    }
    check_value(got, want, "plain API replay");
    rows++;
  }
  (void)fclose(file);
  check(rows == 7U, "all seven plain API rows replayed");
  printf("gap plain replay: %u rows\n", rows);
}

static void replay_gap_numbers(HMODULE xll) {
  FILE *file = fopen("tests/generated/named_numbers.tsv", "r");
  check(file != NULL, "named number data exists");
  if (file == NULL) {
    return;
  }
  Udf2 zigzag = NULL;
  Udf2 primes = NULL;
  if (!load_proc(xll, "xll_zigzag", (void *)&zigzag) ||
      !load_proc(xll, "xll_prime_count", (void *)&primes)) {
    (void)fclose(file);
    return;
  }
  char line[4096];
  unsigned zigzag_rows = 0;
  unsigned prime_rows = 0;
  while (fgets(line, (int)sizeof line, file) != NULL) {
    char *input = strchr(line, '\t');
    char *value = input == NULL ? NULL : strchr(input + 1, '\t');
    if (value == NULL) {
      continue;
    }
    *input = '\0';
    *value++ = '\0';
    char *end = NULL;
    unsigned long long n = strtoull(input + 1, &end, 10);
    if (end == input + 1 || *end != '\0') {
      continue;
    }
    const char *fn = line;
    if (strcmp(fn, "zigzag") == 0 && n <= 24U) {
      /* Parse as u64 first: its conversion has the same rounding as the UDF. */
      check_value(zigzag((double)n, 128.0), (double)strtoull(value, NULL, 10), "zigzag replay");
      zigzag_rows++;
    } else if (strcmp(fn, "prime_count") == 0 && n <= 4095U) {
      check_value(primes((double)n, 128.0), strtod(value, NULL), "prime count replay");
      prime_rows++;
    }
  }
  (void)fclose(file);
  check(zigzag_rows == 25U && prime_rows > 0U, "named replay covers both functions");
  printf("gap named replay: %u zigzag, %u prime count rows\n", zigzag_rows, prime_rows);
}
