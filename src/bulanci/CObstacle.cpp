#include "CObstacle.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bc60 BEGIN
/* 47BC60-47BC85 00025 */
ClassRegEntry obstacleClass(0x7f0, &DAT_004b3804, CObstacle::CreateObject);
// !FUNC 0x0047bc60 END

// !FUNC 0x0047e260 BEGIN
/* 47E260-47E261 00001 */
// Compiler-generated exit callback for obstacleClass.
// !FUNC 0x0047e260 END

// !FUNC 0x00416fb0 BEGIN
/* 416FB0-416FB6 00006 */
char** CObstacle::GetObjectClassTable() {
    return reinterpret_cast<char**>(&obstacleClass);
}
// !FUNC 0x00416fb0 END

// !FUNC 0x00418d00 BEGIN
/* 418D00-418D67 00067 */
void* __cdecl CObstacle::CreateObject() {
    return new CObstacle;
}
// !FUNC 0x00418d00 END
