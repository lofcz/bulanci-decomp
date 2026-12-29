#pragma once

typedef unsigned char uchar;
typedef unsigned short ushort;
typedef unsigned int uint;

typedef __int64 longlong;
typedef unsigned __int64 ulonglong;

#include "Win32.h"

C_ASSERT(sizeof(CRITICAL_SECTION) == 0x18);
