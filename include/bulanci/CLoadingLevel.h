#pragma once

#include "CWindow.h"

class CProgressBar;

class CLoadingLevel : public CWindow {
    CProgressBar* progress;
public:
    enum { ClassId = 0x7fe };
    static ClassRegEntry classInfo;
    void SetProgress(uint bytesLoaded, uint totalBytes);
    CLoadingLevel();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CLoadingLevel) == 0x74);
