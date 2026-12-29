#pragma once

#include "CDSView.h"

class CHistoryView : public CDSView {
public:
    DS_DECLARE_CLASS(0x80f);

    virtual void OnBroadcast(ushort message, uint first, uint second);
    CHistoryView();
    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CHistoryView) == 0x68);
