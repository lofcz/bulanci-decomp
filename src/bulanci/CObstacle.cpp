#include "CObstacle.h"
#include "CDSClassRegistry.h"

ClassRegEntry obstacleClass(CObstacle::ClassId, &gameViewClass, CObstacle::CreateObject);

ClassRegEntry* CObstacle::GetObjectClassTable() {
    return &obstacleClass;
}

void* __cdecl CObstacle::CreateObject() {
    return new CObstacle;
}
