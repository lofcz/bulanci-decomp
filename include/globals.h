#pragma once

typedef unsigned char uchar;
typedef unsigned short ushort;
typedef unsigned int uint;

#include "Win32.h"

C_ASSERT(sizeof(CRITICAL_SECTION) == 0x18);
