#pragma once

#include "CDSView.h"

class CHelpView : public CDSView {
public:
    DS_DECLARE_CLASS(CHelpView);

    virtual void OnCommand(ushort message, uint first, uint second);
    CHelpView();
};
C_ASSERT(sizeof(CHelpView) == 0x68);
