#pragma once

#include "CGameView.h"

class CObstacle : public CGameView {
public:
    DS_DECLARE_CLASS(0x7f0);

    CObstacle();
    virtual ClassRegEntry* GetObjectClassTable();
    explicit CObstacle(const RECT& rect);
};

C_ASSERT(sizeof(CObstacle) == 0x88);
