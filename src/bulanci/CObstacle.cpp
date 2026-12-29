#include "CObstacle.h"
#include "CDSClassRegistry.h"

ClassRegEntry CObstacle::classInfo(ClassId, &CGameView::classInfo, CreateObject);

ClassRegEntry* CObstacle::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CObstacle::CreateObject() {
    return new CObstacle;
}
