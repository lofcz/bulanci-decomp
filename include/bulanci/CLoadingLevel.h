#pragma once

#include "CWindow.h"

class CProgressBar;

class CLoadingLevel : public CWindow {
    CProgressBar* progress;

public:
    DS_DECLARE_CLASS(CLoadingLevel);
    void SetProgress(uint bytesLoaded, uint totalBytes);
    CLoadingLevel();
};
C_ASSERT(sizeof(CLoadingLevel) == 0x74);
