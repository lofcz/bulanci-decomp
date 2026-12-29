#pragma once

#include "CDSView.h"

class CHistoryView : public CDSView {
public:
    DS_DECLARE_CLASS(CHistoryView);

    virtual void OnBroadcast(ushort message, uint first, uint second);
    CHistoryView();
};
C_ASSERT(sizeof(CHistoryView) == 0x68);
