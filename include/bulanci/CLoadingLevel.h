#pragma once

#include "CWindow.h"

class CProgressBar;

class CLoadingLevel : public CWindow {
    CProgressBar* progress;

public:
    DS_DECLARE_CLASS(0x7fe);
    void SetProgress(uint bytesLoaded, uint totalBytes);
    CLoadingLevel();
    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CLoadingLevel) == 0x74);
