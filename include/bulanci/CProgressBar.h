#pragma once

#include "CDSView.h"
#include "ViewRect.h"

class CProgressBar : public CDSView {
    enum { BorderWidth = 1, FillColor = 0xa0a0a0 };
    int total;
    int current;

public:
    DS_DECLARE_CLASS(CProgressBar);

    CProgressBar() {}
    void StoreAndInvalidate(uint value, uint maximum);
    virtual void Render();
    CProgressBar(ViewRect area);
};
C_ASSERT(sizeof(CProgressBar) == 0x70);
