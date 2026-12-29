#ifndef BULANCI_COBSTACLE_H
#define BULANCI_COBSTACLE_H

#include "CGameView.h"

class CObstacle : public CGameView {
public:
    enum { ClassId = 0x7f0 };

    // !DECL 0x00416f60 BEGIN
    CObstacle();
    // !DECL 0x00416f60 END
    // !DECL 0x00416fb0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00416fb0 END
    // !DECL 0x00416fc0 BEGIN
    explicit CObstacle(const RECT& rect);
    // !DECL 0x00416fc0 END
    // !DECL 0x00418d00 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00418d00 END
};

STATIC_ASSERT(sizeof(CObstacle) == 0x88);

#endif
