#pragma once

#include "CGameView.h"

class CObstacle : public CGameView {
public:
    DS_DECLARE_CLASS(CObstacle);

    CObstacle();
    explicit CObstacle(const RECT& rect);
};

C_ASSERT(sizeof(CObstacle) == 0x88);
