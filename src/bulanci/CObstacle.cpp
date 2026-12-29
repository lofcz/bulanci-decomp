#include "CObstacle.h"

// !FUNC 0x00416fb0 BEGIN
/* 416FB0-416FB6 00006 */
uchar* CObstacle::CObstacle_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b37a8);
}
// !FUNC 0x00416fb0 END

// !FUNC 0x00418d00 BEGIN
/* 418D00-418D67 00067 */
void* __cdecl CObstacle::CreateObject() {
    return new CObstacle;
}
// !FUNC 0x00418d00 END
