#ifndef _BULANCI_GLOBALS_H
#define _BULANCI_GLOBALS_H

#define GLUE(a, b) a##b
#define STATIC_ASSERT(cond) typedef char GLUE(static_assertion_failed, __LINE__)[(cond) ? 1 : -1]

typedef unsigned char uchar;
typedef unsigned short ushort;
typedef unsigned int uint;
typedef unsigned long ulong;

typedef __int64 longlong;
typedef unsigned __int64 ulonglong;

#include "Win32.h"

typedef int BOOL;
typedef unsigned char BYTE;
typedef unsigned short WORD;
typedef unsigned long DWORD;
typedef long HRESULT;
typedef char CHAR;
typedef wchar_t WCHAR;
typedef int errno_t;
typedef void *PVOID;
typedef void *LPVOID;

struct RECT {
    long left;
    long top;
    long right;
    long bottom;
};

struct HWND__;
typedef struct HWND__ *HWND;
typedef unsigned int UINT;
typedef unsigned int WPARAM;
typedef long LPARAM;
typedef long LRESULT;

typedef void *HANDLE;
typedef void *HMODULE;
typedef void *HINSTANCE;

#define DWORD_PTR DWORD

struct _RTL_CRITICAL_SECTION_DEBUG;
struct _RTL_CRITICAL_SECTION {
    _RTL_CRITICAL_SECTION_DEBUG* DebugInfo;
    long LockCount;
    long RecursionCount;
    HANDLE OwningThread;
    HANDLE LockSemaphore;
    DWORD_PTR SpinCount;
};
typedef struct _RTL_CRITICAL_SECTION CRITICAL_SECTION;
typedef CRITICAL_SECTION *LPCRITICAL_SECTION;
STATIC_ASSERT(sizeof(CRITICAL_SECTION) == 0x18);

#define NULL 0
#define TRUE 1
#define FALSE 0

#include "bulanci/bulanci_fwd.h"
#include "bulanci/EngineGlobals.h"

#endif
