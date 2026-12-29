/* Declarations of the part of the Excel C API (12) that this add-in uses.
   Written for this repository from the public description of the interface; it is not a copy of the
   Microsoft header. The layout is the one of the 64-bit XLOPER12. */
#ifndef RM_XLCALL_H
#define RM_XLCALL_H
#include <stdint.h>

typedef uint16_t XCHAR;
typedef uint32_t DWORD32;
typedef struct xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct {
            struct xloper12 *lparray;
            int32_t rows;
            int32_t columns;
        } array;
    } val;
    DWORD32 xltype;
} XLOPER12, *LPXLOPER12;

#define xltypeNum 0x0001
#define xltypeStr 0x0002
#define xltypeBool 0x0004
#define xltypeErr 0x0010
#define xltypeMulti 0x0040
#define xltypeMissing 0x0080
#define xltypeNil 0x0100
#define xltypeInt 0x0800

#define xlerrDiv0 7
#define xlerrValue 15
#define xlerrNum 36
#define xlerrNA 42

/* Function numbers of the callback. */
#define xlfRegister 149
#define xlFree (0 | 0x4000)
#define xlGetName (9 | 0x4000)
#define xlretSuccess 0

/* The callback into Excel: the function number, the result, the number of arguments and the arguments. */
typedef int (*rm_excel12v_fn)(int xlfn, LPXLOPER12 result, int count, LPXLOPER12 *args);
#endif
