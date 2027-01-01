/* .Call layer of the R package: one entry point that calls the C library of capi/.
 * Whole numbers cross as decimal strings (or as R numbers up to 2^53); results are strings. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_sequences.h"

typedef rm_sequences_u128 u128;
typedef rm_sequences_i128 i128;
typedef RmSequencesErrorDetail Detail;

enum Shape {
  S_U64_U64, S_U32_U64, S_U32U32_U64, S_U32U64_U64, S_U64U64_U64, S_MOBIUS, S_U64_U32,
  S_ISPRIME, S_FIBIDX, S_POLYIDX, S_INTO, S_TRANSFORM, S_EULER, S_BM, S_GUESS, S_NTH, S_NTHMOD,
  S_U32_U128, S_ZIG64, S_ZIG128, S_BERN, S_GENO
};

typedef struct { const char *name; enum Shape shape; void *fn; } Entry;

#define E(n, s) { #n, s, (void *)rm_sequences_##n }
static const Entry TABLE[] = {
  E(totient, S_U64_U64), E(divisor_count, S_U64_U64), E(next_prime, S_U64_U64),
  E(prev_prime, S_U64_U64), E(radical, S_U64_U64),
  E(catalan, S_U32_U64), E(bell, S_U32_U64), E(factorial, S_U32_U64),
  E(double_factorial, S_U32_U64), E(subfactorial, S_U32_U64), E(fibonacci, S_U32_U64),
  E(lucas, S_U32_U64), E(nth_prime, S_U32_U64),
  E(stirling2, S_U32U32_U64), E(stirling1, S_U32U32_U64),
  E(divisor_sigma, S_U32U64_U64), E(polygonal, S_U32U64_U64), E(pyramidal, S_U32U64_U64),
  E(binomial, S_U64U64_U64),
  E(mobius, S_MOBIUS), E(omega, S_U64_U32), E(big_omega, S_U64_U32), E(is_prime, S_ISPRIME),
  E(fibonacci_index, S_FIBIDX), E(polygonal_index, S_POLYIDX),
  E(fibonacci_into, S_INTO), E(partitions_into, S_INTO), E(distinct_partitions_into, S_INTO),
  E(primes_into, S_INTO),
  E(binomial_transform, S_TRANSFORM), E(inverse_binomial_transform, S_TRANSFORM),
  E(mobius_transform, S_TRANSFORM), E(inverse_mobius_transform, S_TRANSFORM),
  E(euler_transform, S_EULER), E(inverse_euler_transform, S_EULER),
  E(berlekamp_massey, S_BM), E(guess_linear_recurrence, S_GUESS),
  E(linear_recurrence_nth, S_NTH), E(linear_recurrence_nth_mod, S_NTHMOD),
  E(motzkin, S_U32_U64), E(schroeder_large, S_U32_U64), E(schroeder_small, S_U32_U64),
  E(motzkin_u128, S_U32_U128), E(schroeder_large_u128, S_U32_U128),
  E(schroeder_small_u128, S_U32_U128),
  E(zigzag, S_ZIG64), E(zigzag_u128, S_ZIG128), E(bernoulli, S_BERN), E(genocchi, S_GENO),
};
#undef E

/* ---- numbers ---- */

static const u128 U128_MAX = ~(u128)0;

static int parse_mag(SEXP x, R_xlen_t i, u128 *mag, int *neg) {
  *neg = 0;
  *mag = 0;
  if (TYPEOF(x) == STRSXP) {
    if (STRING_ELT(x, i) == NA_STRING) return 0;
    const char *s = CHAR(STRING_ELT(x, i));
    if (*s == '-') { *neg = 1; s++; } else if (*s == '+') { s++; }
    if (*s == '\0') return 0;
    for (; *s != '\0'; s++) {
      if (*s < '0' || *s > '9') return 0;
      unsigned d = (unsigned)(*s - '0');
      if (*mag > (U128_MAX - d) / 10) return 0;
      *mag = *mag * 10 + d;
    }
    return 1;
  }
  if (TYPEOF(x) == REALSXP) {
    double d = REAL(x)[i];
    if (!isfinite(d) || d != floor(d) || fabs(d) > 9007199254740992.0) return 0;
    *neg = d < 0;
    *mag = (u128)fabs(d);
    return 1;
  }
  if (TYPEOF(x) == INTSXP) {
    int v = INTEGER(x)[i];
    if (v == NA_INTEGER) return 0;
    *neg = v < 0;
    *mag = (u128)(v < 0 ? -(long long)v : (long long)v);
    return 1;
  }
  return 0;
}

/* Refused inputs raise an error whose message starts with "ricemath-input:<position>:".
 * The R layer reads that prefix and makes the condition of class ricemath_error. */
#define INPUT_ERR "ricemath-input:%d:"
#define RANGE_MSG "must be a whole number in range (a number up to 2^53 or a decimal string)"

static u128 get_unsigned(SEXP x, R_xlen_t i, u128 limit, int pos) {
  u128 mag;
  int neg;
  if (Rf_xlength(x) <= i || !parse_mag(x, i, &mag, &neg) || (neg && mag != 0) || mag > limit)
    Rf_error(INPUT_ERR " " RANGE_MSG, pos);
  return mag;
}

static i128 get_signed(SEXP x, R_xlen_t i, int pos) {
  u128 mag;
  int neg;
  u128 half = (u128)1 << 127;
  if (Rf_xlength(x) <= i || !parse_mag(x, i, &mag, &neg) || mag > (neg ? half : half - 1))
    Rf_error(INPUT_ERR " " RANGE_MSG, pos);
  if (neg) return (i128)(0 - mag);
  return (i128)mag;
}

/* One scalar argument: k is the 0-based index in the argument list, so the position is k + 1. */
static u128 one_arg(SEXP l, int k, u128 limit) {
  SEXP x = VECTOR_ELT(l, k);
  if (Rf_xlength(x) != 1)
    Rf_error(INPUT_ERR " must be one whole number, not a vector of %lld values", k + 1,
             (long long)Rf_xlength(x));
  return get_unsigned(x, 0, limit, k + 1);
}

static uint64_t arg_u64(SEXP l, int k) { return (uint64_t)one_arg(l, k, UINT64_MAX); }
static uint32_t arg_u32(SEXP l, int k) { return (uint32_t)one_arg(l, k, UINT32_MAX); }
static size_t arg_len(SEXP l, int k) { return (size_t)one_arg(l, k, (u128)1 << 31); }

static void fmt_u128(u128 v, char *buf) {
  char tmp[48];
  int n = 0;
  do { tmp[n++] = (char)('0' + (int)(v % 10)); v /= 10; } while (v != 0);
  for (int i = 0; i < n; i++) buf[i] = tmp[n - 1 - i];
  buf[n] = '\0';
}

static void fmt_i128(i128 v, char *buf) {
  if (v < 0) {
    buf[0] = '-';
    fmt_u128((u128)0 - (u128)v, buf + 1);
  } else {
    fmt_u128((u128)v, buf);
  }
}

static void set_u(SEXP s, R_xlen_t i, u128 v) { char b[48]; fmt_u128(v, b); SET_STRING_ELT(s, i, Rf_mkChar(b)); }
static void set_i(SEXP s, R_xlen_t i, i128 v) { char b[48]; fmt_i128(v, b); SET_STRING_ELT(s, i, Rf_mkChar(b)); }

/* Memory for buffers (16-byte aligned): R frees it at the end of the call, also after an error. */
static void *buf(size_t n, size_t size) {
  if (n > ((size_t)1 << 31)) Rf_error("the buffer is too large");
  char *p = R_alloc(n * size + 16, 1);
  char *q = (char *)(((uintptr_t)p + 15) & ~(uintptr_t)15);
  memset(q, 0, n * size);
  return q;
}

static void check_vec(SEXP x) {
  if (TYPEOF(x) != STRSXP && TYPEOF(x) != REALSXP && TYPEOF(x) != INTSXP && !Rf_isNull(x))
    Rf_error("a list of whole numbers is needed");
}

static i128 *get_i128_vec(SEXP x, size_t *len) {
  check_vec(x);
  size_t n = (size_t)Rf_xlength(x);
  i128 *v = buf(n, sizeof(i128));
  for (size_t i = 0; i < n; i++) v[i] = get_signed(x, (R_xlen_t)i, 0);
  *len = n;
  return v;
}

static uint64_t *get_u64_vec(SEXP x, size_t *len) {
  check_vec(x);
  size_t n = (size_t)Rf_xlength(x);
  uint64_t *v = buf(n, sizeof(uint64_t));
  for (size_t i = 0; i < n; i++)
    v[i] = (uint64_t)get_unsigned(x, (R_xlen_t)i, UINT64_MAX, 0);
  *len = n;
  return v;
}

/* ---- the entry point ---- */

typedef int32_t (*F_u64_u64)(uint64_t, uint64_t *, Detail *);
typedef int32_t (*F_u32_u64)(uint32_t, uint64_t *, Detail *);
typedef int32_t (*F_u32u32_u64)(uint32_t, uint32_t, uint64_t *, Detail *);
typedef int32_t (*F_u32u64_u64)(uint32_t, uint64_t, uint64_t *, Detail *);
typedef int32_t (*F_u64u64_u64)(uint64_t, uint64_t, uint64_t *, Detail *);
typedef int32_t (*F_mobius)(uint64_t, int8_t *, Detail *);
typedef int32_t (*F_u64_u32)(uint64_t, uint32_t *, Detail *);
typedef int32_t (*F_isprime)(uint64_t, int32_t *, Detail *);
typedef int32_t (*F_fibidx)(u128, uint32_t *, int32_t *, Detail *);
typedef int32_t (*F_polyidx)(uint32_t, uint64_t, uint64_t *, int32_t *, Detail *);
typedef int32_t (*F_into)(uint64_t *, size_t, Detail *);
typedef int32_t (*F_transform)(const i128 *, size_t, i128 *, size_t, Detail *);
typedef int32_t (*F_euler)(const i128 *, size_t, i128 *, size_t, i128 *, size_t, Detail *);
typedef int32_t (*F_bm)(const uint64_t *, size_t, uint64_t, uint64_t *, size_t, uint64_t *, size_t, size_t *, Detail *);
typedef int32_t (*F_guess)(const i128 *, size_t, i128 *, size_t, uint64_t *, size_t, size_t *, int32_t *, Detail *);
typedef int32_t (*F_nth)(const i128 *, size_t, const i128 *, size_t, uint64_t, i128 *, size_t, i128 *, Detail *);
typedef int32_t (*F_nthmod)(const uint64_t *, size_t, const uint64_t *, size_t, uint64_t, uint64_t, uint64_t *, size_t, uint64_t *, Detail *);

typedef int32_t (*F_u32_u128)(uint32_t, u128 *, Detail *);
typedef int32_t (*F_zig64)(uint32_t, u128 *, size_t, uint64_t *, Detail *);
typedef int32_t (*F_zig128)(uint32_t, u128 *, size_t, u128 *, Detail *);
typedef int32_t (*F_bern)(uint32_t, u128 *, size_t, i128 *, u128 *, Detail *);
typedef int32_t (*F_geno)(uint32_t, u128 *, size_t, i128 *, Detail *);

/* The work buffer of the named numbers: 2 (n + 1) u128 entries, as the C library says. */
/* The C library answers Overflow for an index above 200 before it reads the work buffer. */
#define MAX_NAMED_INDEX 200
static u128 *named_work(uint32_t n, size_t *len) {
  *len = 2 * ((size_t)(n > MAX_NAMED_INDEX ? MAX_NAMED_INDEX : n) + 1);
  return buf(*len, sizeof(u128));
}

static void need(SEXP args, int n) {
  if (TYPEOF(args) != VECSXP || Rf_length(args) != n) Rf_error("wrong number of arguments (%d needed)", n);
}

SEXP rm_call(SEXP name, SEXP args) {
  if (TYPEOF(name) != STRSXP || Rf_length(name) != 1) Rf_error("the function name must be one string");
  const Entry *e = NULL;
  for (size_t i = 0; i < sizeof TABLE / sizeof TABLE[0]; i++)
    if (strcmp(TABLE[i].name, CHAR(STRING_ELT(name, 0))) == 0) e = &TABLE[i];
  if (e == NULL) Rf_error("unknown function");
  Detail d;
  memset(&d, 0, sizeof d);
  int32_t code = 0;
  SEXP value = R_NilValue;
  PROTECT_INDEX pi;
  PROTECT_WITH_INDEX(value, &pi);
  uint64_t o64 = 0;
  switch (e->shape) {
  case S_U64_U64: case S_U32_U64: case S_U32U32_U64: case S_U32U64_U64: case S_U64U64_U64:
  case S_U64_U32: case S_ISPRIME: case S_MOBIUS: {
    int32_t found = 0;
    uint32_t o32 = 0;
    int8_t o8 = 0;
    int32_t oi = 0;
    if (e->shape == S_U64_U64) { need(args, 1); code = ((F_u64_u64)e->fn)(arg_u64(args, 0), &o64, &d); }
    if (e->shape == S_U32_U64) { need(args, 1); code = ((F_u32_u64)e->fn)(arg_u32(args, 0), &o64, &d); }
    if (e->shape == S_U32U32_U64) { need(args, 2); code = ((F_u32u32_u64)e->fn)(arg_u32(args, 0), arg_u32(args, 1), &o64, &d); }
    if (e->shape == S_U32U64_U64) { need(args, 2); code = ((F_u32u64_u64)e->fn)(arg_u32(args, 0), arg_u64(args, 1), &o64, &d); }
    if (e->shape == S_U64U64_U64) { need(args, 2); code = ((F_u64u64_u64)e->fn)(arg_u64(args, 0), arg_u64(args, 1), &o64, &d); }
    if (e->shape == S_U64_U32) { need(args, 1); code = ((F_u64_u32)e->fn)(arg_u64(args, 0), &o32, &d); o64 = o32; }
    if (e->shape == S_ISPRIME) { need(args, 1); code = ((F_isprime)e->fn)(arg_u64(args, 0), &oi, &d); o64 = (uint64_t)oi; }
    if (e->shape == S_MOBIUS) { need(args, 1); code = ((F_mobius)e->fn)(arg_u64(args, 0), &o8, &d); }
    (void)found;
    REPROTECT(value = Rf_allocVector(STRSXP, 1), pi);
    if (e->shape == S_MOBIUS) set_i(value, 0, o8); else set_u(value, 0, o64);
    break;
  }
  case S_U32_U128: {
    need(args, 1);
    u128 o = 0;
    code = ((F_u32_u128)e->fn)(arg_u32(args, 0), &o, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, 1), pi);
    set_u(value, 0, o);
    break;
  }
  case S_ZIG64: case S_ZIG128: {
    need(args, 1);
    uint32_t n = arg_u32(args, 0);
    size_t wl;
    u128 *work = named_work(n, &wl);
    u128 o = 0;
    uint64_t o6 = 0;
    if (e->shape == S_ZIG64) { code = ((F_zig64)e->fn)(n, work, wl, &o6, &d); o = o6; }
    else code = ((F_zig128)e->fn)(n, work, wl, &o, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, 1), pi);
    set_u(value, 0, o);
    break;
  }
  case S_BERN: {
    need(args, 1);
    uint32_t n = arg_u32(args, 0);
    size_t wl;
    u128 *work = named_work(n, &wl);
    i128 num = 0;
    u128 den = 0;
    code = ((F_bern)e->fn)(n, work, wl, &num, &den, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, 2), pi);
    set_i(value, 0, num);
    set_u(value, 1, den);
    break;
  }
  case S_GENO: {
    need(args, 1);
    uint32_t n = arg_u32(args, 0);
    size_t wl;
    u128 *work = named_work(n, &wl);
    i128 o = 0;
    code = ((F_geno)e->fn)(n, work, wl, &o, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, 1), pi);
    set_i(value, 0, o);
    break;
  }
  case S_FIBIDX: {
    need(args, 1);
    u128 x = one_arg(args, 0, U128_MAX);
    uint32_t o = 0;
    int32_t found = 0;
    code = ((F_fibidx)e->fn)(x, &o, &found, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, 2), pi);
    set_u(value, 0, (u128)found);
    set_u(value, 1, o);
    break;
  }
  case S_POLYIDX: {
    need(args, 2);
    int32_t found = 0;
    code = ((F_polyidx)e->fn)(arg_u32(args, 0), arg_u64(args, 1), &o64, &found, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, 2), pi);
    set_u(value, 0, (u128)found);
    set_u(value, 1, o64);
    break;
  }
  case S_INTO: {
    need(args, 1);
    size_t n = arg_len(args, 0);
    uint64_t *out = buf(n, sizeof *out);
    code = ((F_into)e->fn)(out, n, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, (R_xlen_t)n), pi);
    for (size_t i = 0; i < n; i++) set_u(value, (R_xlen_t)i, out[i]);
    break;
  }
  case S_TRANSFORM: {
    need(args, 2);
    size_t n;
    i128 *a = get_i128_vec(VECTOR_ELT(args, 0), &n);
    size_t m = arg_len(args, 1);
    i128 *out = buf(m, sizeof *out);
    code = ((F_transform)e->fn)(a, n, out, m, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, (R_xlen_t)m), pi);
    for (size_t i = 0; i < m; i++) set_i(value, (R_xlen_t)i, out[i]);
    break;
  }
  case S_EULER: {
    need(args, 3);
    size_t n;
    i128 *a = get_i128_vec(VECTOR_ELT(args, 0), &n);
    size_t m = arg_len(args, 1);
    size_t w = arg_len(args, 2);
    i128 *out = buf(m, sizeof *out);
    i128 *work = buf(w, sizeof *work);
    code = ((F_euler)e->fn)(a, n, out, m, work, w, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, (R_xlen_t)m), pi);
    for (size_t i = 0; i < m; i++) set_i(value, (R_xlen_t)i, out[i]);
    break;
  }
  case S_BM: {
    need(args, 4);
    size_t n;
    uint64_t *seq = get_u64_vec(VECTOR_ELT(args, 0), &n);
    uint64_t p = arg_u64(args, 1);
    size_t m = arg_len(args, 2);
    size_t w = arg_len(args, 3);
    uint64_t *out = buf(m, sizeof *out);
    uint64_t *work = buf(w, sizeof *work);
    size_t written = 0;
    code = ((F_bm)e->fn)(seq, n, p, out, m, work, w, &written, &d);
    if (written > m) written = m;
    REPROTECT(value = Rf_allocVector(STRSXP, (R_xlen_t)written + 1), pi);
    set_u(value, 0, written);
    for (size_t i = 0; i < written; i++) set_u(value, (R_xlen_t)i + 1, out[i]);
    break;
  }
  case S_GUESS: {
    need(args, 3);
    size_t n;
    i128 *seq = get_i128_vec(VECTOR_ELT(args, 0), &n);
    size_t m = arg_len(args, 1);
    size_t w = arg_len(args, 2);
    i128 *out = buf(m, sizeof *out);
    uint64_t *work = buf(w, sizeof *work);
    size_t written = 0;
    int32_t found = 0;
    code = ((F_guess)e->fn)(seq, n, out, m, work, w, &written, &found, &d);
    if (written > m) written = m;
    REPROTECT(value = Rf_allocVector(STRSXP, (R_xlen_t)written + 2), pi);
    set_u(value, 0, (u128)found);
    set_u(value, 1, written);
    for (size_t i = 0; i < written; i++) set_i(value, (R_xlen_t)i + 2, out[i]);
    break;
  }
  case S_NTH: {
    need(args, 4);
    size_t nc, ni;
    i128 *c = get_i128_vec(VECTOR_ELT(args, 0), &nc);
    i128 *init = get_i128_vec(VECTOR_ELT(args, 1), &ni);
    uint64_t n = arg_u64(args, 2);
    size_t w = arg_len(args, 3);
    i128 *work = buf(w, sizeof *work);
    i128 out = 0;
    code = ((F_nth)e->fn)(c, nc, init, ni, n, work, w, &out, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, 1), pi);
    set_i(value, 0, out);
    break;
  }
  case S_NTHMOD: {
    need(args, 5);
    size_t nc, ni;
    uint64_t *c = get_u64_vec(VECTOR_ELT(args, 0), &nc);
    uint64_t *init = get_u64_vec(VECTOR_ELT(args, 1), &ni);
    uint64_t n = arg_u64(args, 2);
    uint64_t p = arg_u64(args, 3);
    size_t w = arg_len(args, 4);
    uint64_t *work = buf(w, sizeof *work);
    uint64_t out = 0;
    code = ((F_nthmod)e->fn)(c, nc, init, ni, n, p, work, w, &out, &d);
    REPROTECT(value = Rf_allocVector(STRSXP, 1), pi);
    set_u(value, 0, out);
    break;
  }
  }
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 6));
  SEXP names = PROTECT(Rf_allocVector(STRSXP, 6));
  const char *nm[6] = {"code", "kind", "position", "field", "reason", "value"};
  for (int i = 0; i < 6; i++) SET_STRING_ELT(names, i, Rf_mkChar(nm[i]));
  Rf_setAttrib(res, R_NamesSymbol, names);
  int32_t kind = rm_sequences_error_kind(code);
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(kind));
  SET_VECTOR_ELT(res, 1, Rf_mkString(rm_sequences_error_kind_name(kind)));
  SET_VECTOR_ELT(res, 2, Rf_ScalarInteger(code / 256));
  SET_VECTOR_ELT(res, 3, Rf_mkString(d.field));
  SET_VECTOR_ELT(res, 4, Rf_mkString(d.reason));
  SET_VECTOR_ELT(res, 5, value);
  UNPROTECT(3);
  return res;
}

SEXP rm_version(void) { return Rf_mkString(rm_sequences_version()); }

static const R_CallMethodDef CALLS[] = {
  {"rm_call", (DL_FUNC)&rm_call, 2},
  {"rm_version", (DL_FUNC)&rm_version, 0},
  {NULL, NULL, 0},
};

void R_init_ricemathsequences(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
