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
