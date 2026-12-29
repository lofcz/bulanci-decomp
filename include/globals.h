#pragma once

#define GLUE(a, b) a##b
#define STATIC_ASSERT(cond) typedef char GLUE(static_assertion_failed, __LINE__)[(cond) ? 1 : -1]

typedef unsigned char uchar;
typedef unsigned short ushort;
typedef unsigned int uint;
typedef unsigned long ulong;

typedef __int64 longlong;
typedef unsigned __int64 ulonglong;

#include "Win32.h"

STATIC_ASSERT(sizeof(CRITICAL_SECTION) == 0x18);

#include "bulanci/bulanci_fwd.h"
#include "bulanci/EngineGlobals.h"
