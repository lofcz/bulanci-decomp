#include "CLoadingLevel.h"

// !FUNC 0x0040dfb0 BEGIN
/* 40DFB0-40E0FD 0014D */
// !FUNC 0x0040dfb0 END

// !FUNC 0x0040e100 BEGIN
/* 40E100-40E106 00006 */
uchar* CLoadingLevel::CLoadingLevel_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b3618);
}
// !FUNC 0x0040e100 END

// !FUNC 0x0040ef60 BEGIN
CLoadingLevel* CLoadingLevel::CreateObject() {
    return new CLoadingLevel;
}
// !FUNC 0x0040ef60 END
