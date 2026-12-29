#pragma once

#include "CDSView.h"

class CHelpView : public CDSView {
public:
    DS_DECLARE_CLASS(0x81d);

    virtual void OnCommand(ushort message, uint first, uint second);
    CHelpView();
    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CHelpView) == 0x68);
