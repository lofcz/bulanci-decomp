#ifndef BULANCI_CPROGRESSBAR_H
#define BULANCI_CPROGRESSBAR_H

#include "CDSView.h"
#include "ViewRect.h"

class CProgressBar : public CDSView {
    enum { BorderWidth = 1, FillColor = 0xa0a0a0 };
    int total;
    int current;

public:
    enum { ClassId = 0x7fd };

    CProgressBar() {}
    // !DECL 0x0040ab90 BEGIN
    void StoreAndInvalidate(uint value, uint maximum);
    // !DECL 0x0040ab90 END
    // !DECL 0x0040ad80 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040ad80 END
    // !DECL 0x0040b1f0 BEGIN
    virtual void Render();
    // !DECL 0x0040b1f0 END
    // !DECL 0x0040bd50 BEGIN
    static void* CreateObject();
    // !DECL 0x0040bd50 END
    // !DECL 0x0040df70 BEGIN
    CProgressBar(ViewRect area);
    // !DECL 0x0040df70 END
};
STATIC_ASSERT(sizeof(CProgressBar) == 0x70);

#endif
