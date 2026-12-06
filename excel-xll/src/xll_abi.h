/* xll_abi.h: own declarations of the Excel C API that the XLL uses.
 * Written from the public C API reference (interface facts: type codes, error
 * codes, function numbers, structure layout). It is not a copy of any
 * Microsoft SDK file. 64-bit Windows only: the layout below is the x64 one. */
#ifndef XLL_ABI_H
#define XLL_ABI_H
#include <stddef.h>
#include <stdint.h>

#ifndef _WIN64
#error "xll_abi.h describes the 64-bit Windows layout only"
#endif

typedef wchar_t XCHAR; /* 16-bit UTF-16 code unit on Windows */

typedef struct XLOPER12 {
  union {
    double num;
    XCHAR *str; /* first unit is the length */
    int32_t err;
    int32_t w;
    struct {
      struct XLOPER12 *lparray;
      int32_t rows;
      int32_t columns;
    } array;
    /* The cell reference member (2-byte count, 2 bytes padding, four 4-byte
     * indices) takes 20 bytes: it fixes the union size. */
    unsigned char sref_size[20];
  } val;
  uint32_t xltype;
} XLOPER12;

/* Derivation: the 20-byte member is rounded up to 24 by the 8-byte alignment of
 * the double and the pointers, so xltype sits at offset 24; 24 + 4 = 28 is
 * rounded up to 32 by the same alignment. */
_Static_assert(sizeof(XCHAR) == 2, "XCHAR is 16 bits");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype is at offset 24");

enum {
  xltypeNum = 0x0001,
  xltypeStr = 0x0002,
  xltypeErr = 0x0010,
  xltypeMulti = 0x0040,
  xltypeMissing = 0x0080,
  xltypeNil = 0x0100,
  xltypeInt = 0x0800,
  xlbitXLFree = 0x1000,
  xlbitDLLFree = 0x4000
};

enum {
  xlerrNull = 0,
  xlerrDiv0 = 7,
  xlerrValue = 15,
  xlerrRef = 23,
  xlerrName = 29,
  xlerrNum = 36,
  xlerrNA = 42
};

enum { xlretSuccess = 0 };

/* Function numbers. xlFree, xlGetName and xlCoerce are special numbers: the bit
 * xlSpecial (0x4000) is set in the number that Excel12v receives. */
enum {
  xlSpecial = 0x4000,
  xlfRegister = 149,
  xlFree = xlSpecial, /* function number 0 */
  xlGetName = 9 | xlSpecial,
  xlCoerce = 17 | xlSpecial
};

/* Excel12v as exported by the host as MdCallBack12. */
typedef int (*Excel12vProc)(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *result);

#endif
