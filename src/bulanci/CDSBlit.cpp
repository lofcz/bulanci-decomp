#include "CDSBlit.h"

// !FUNC 0x00435c70 BEGIN
/* 435C70-435CB7 00047 */
int CDSBlit::MapBitCountToFormat(int bitCount) {
    switch (bitCount) {
    case 1:  return 0;
    case 2:  return 1;
    case 4:  return 2;
    case 8:  return 3;
    case 16: return 4;
    case 24: return 5;
    case 32: return 6;
    default: return 7;
    }
}
// !FUNC 0x00435c70 END
