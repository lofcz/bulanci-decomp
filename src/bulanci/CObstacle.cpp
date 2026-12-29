#include "CObstacle.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bc60 BEGIN
ClassRegEntry obstacleClass(CObstacle::ClassId, &gameViewClass, CObstacle::CreateObject);
// !FUNC 0x0047bc60 END

// !FUNC 0x0047e260 BEGIN
// !FUNC 0x0047e260 END

// !FUNC 0x00416fb0 BEGIN
ClassRegEntry* CObstacle::GetObjectClassTable() {
    return &obstacleClass;
}
// !FUNC 0x00416fb0 END

// !FUNC 0x00418d00 BEGIN
void* __cdecl CObstacle::CreateObject() {
    return new CObstacle;
}
// !FUNC 0x00418d00 END
