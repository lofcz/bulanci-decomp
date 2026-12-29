#pragma once

#include "CGameView.h"

class CObstacle : public CGameView {
public:
    enum { ClassId = 0x7f0 };
    static ClassRegEntry classInfo;

    CObstacle();
    virtual ClassRegEntry* GetObjectClassTable();
    explicit CObstacle(const RECT& rect);
    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CObstacle) == 0x88);
