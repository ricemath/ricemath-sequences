/* Document check: the example lines of docs/excel-xll.md equal the output of the exported UDFs,
 * and the document names every registered Excel id. Linked into the harness. */
#include <windows.h>

#include <stdio.h>
#include <string.h>

#include "xll_abi.h"

#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_FENCE "```text\n"
#define DOC_CAP 262144U
#define LINE_CAP 160U
#define LINE_COUNT 4U

typedef XLOPER12 *(*DocUdf1)(double);
typedef XLOPER12 *(*DocUdf2)(double, double);

static char g_doc[DOC_CAP];

/* Text of one UDF result with 12 significant digits, or the error name. */
static void render(const XLOPER12 *op, char *out, size_t cap) {
  if (op == NULL) {
    (void)snprintf(out, cap, "no result");
  } else if (op->xltype == xltypeNum) {
    (void)snprintf(out, cap, "%.12g", op->val.num);
  } else if (op->xltype == xltypeErr && op->val.err == xlerrNum) {
    (void)snprintf(out, cap, "#NUM!");
  } else if (op->xltype == xltypeErr && op->val.err == xlerrValue) {
    (void)snprintf(out, cap, "#VALUE!");
  } else {
    (void)snprintf(out, cap, "other result type");
  }
}

static int find(HMODULE xll, const char *name, void *slot) {
  FARPROC address = GetProcAddress(xll, name);
  if (address == NULL) {
    printf("FAIL: docs: export %s is missing\n", name);
    return 0;
  }
  memcpy(slot, (const void *)&address, sizeof address);
  return 1;
}

static int make_lines(HMODULE xll, char (*lines)[LINE_CAP]) {
  DocUdf1 totient = NULL;
  DocUdf1 fibonacci = NULL;
  DocUdf2 binomial = NULL;
  if (!find(xll, "xll_totient", (void *)&totient) ||
      !find(xll, "xll_fibonacci", (void *)&fibonacci) ||
      !find(xll, "xll_binomial", (void *)&binomial)) {
    return 0;
  }
  char text[64];
  render(totient(360.0), text, sizeof text);
  (void)snprintf(lines[0], LINE_CAP, "=SEQUENCES.TOTIENT(360) -> %s", text);
  render(fibonacci(50.0), text, sizeof text);
  (void)snprintf(lines[1], LINE_CAP, "=SEQUENCES.FIBONACCI(50) -> %s", text);
  render(binomial(30.0, 15.0), text, sizeof text);
  (void)snprintf(lines[2], LINE_CAP, "=SEQUENCES.BINOMIAL(30, 15) -> %s", text);
  render(totient(-1.0), text, sizeof text);
  (void)snprintf(lines[3], LINE_CAP, "=SEQUENCES.TOTIENT(-1) -> %s", text);
  return 1;
}

static int read_doc(void) {
  FILE *file = fopen(DOC_PATH, "rb");
  if (file == NULL) {
    printf("FAIL: docs: %s does not exist\n", DOC_PATH);
    return 0;
  }
  size_t used = fread(g_doc, 1, DOC_CAP - 1U, file);
  (void)fclose(file);
  g_doc[used] = '\0';
  return 1;
}

/* Compare the lines of the text block after the marker; print the first difference. */
static int compare_block(const char (*lines)[LINE_CAP]) {
  const char *at = strstr(g_doc, DOC_MARKER);
  if (at == NULL) {
    printf("FAIL: docs: marker line is missing\n");
    return 1;
  }
  at = strstr(at, DOC_FENCE);
  if (at == NULL) {
    printf("FAIL: docs: text block after the marker is missing\n");
    return 1;
  }
  at += strlen(DOC_FENCE);
  for (size_t i = 0; i < LINE_COUNT; i++) {
    const char *end = strchr(at, '\n');
    size_t length = end == NULL ? strlen(at) : (size_t)(end - at);
    if (length != strlen(lines[i]) || strncmp(at, lines[i], length) != 0) {
      printf("FAIL: docs: line %u differs\n  document: %.*s\n  harness:  %s\n", (unsigned)(i + 1U),
             (int)length, at, lines[i]);
      return 1;
    }
    at = end == NULL ? at + length : end + 1;
  }
  if (strncmp(at, "```", 3) != 0) {
    printf("FAIL: docs: the text block has more lines than the harness prints\n");
    return 1;
  }
  return 0;
}

static int check_names(void) {
  static const char *const names[] = {
#define X(name, NAME, shape, types, args, help) "SEQUENCES." #NAME,
#include "udf_list.h"
#undef X
  };
  int failures = 0;
  for (size_t i = 0; i < sizeof names / sizeof names[0]; i++) {
    char token[96];
    (void)snprintf(token, sizeof token, "`%s`", names[i]);
    if (strstr(g_doc, token) == NULL) {
      printf("FAIL: docs: %s is not named in %s\n", names[i], DOC_PATH);
      failures++;
    }
  }
  return failures;
}

/* Returns the number of differences; the path is relative to the working folder of the gate. */
int docs_check(HMODULE xll);
int docs_check(HMODULE xll) {
  static char lines[LINE_COUNT][LINE_CAP];
  if (!read_doc()) {
    return 1;
  }
  int failures = check_names();
  if (!make_lines(xll, lines)) {
    return failures + 1;
  }
  const char (*shown)[LINE_CAP] = (const char (*)[LINE_CAP])lines;
  failures += compare_block(shown);
  printf("docs: %d differences\n", failures);
  return failures;
}
