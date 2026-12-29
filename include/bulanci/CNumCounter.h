#pragma once

#include "CControls.h"

class CNumCounter : public CDSView, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    enum Image { DigitStrip, DigitFrame, ImageCount };
    enum Digit { Hundreds, Tens, Ones, DigitCount };
    enum { DigitGap = 2, Modulus = 1000, Maximum = Modulus - 1, ScrollTimer = 0, ScrollIntervalMs = 100 };
    enum { NegativeColor = 0xff0000, NegativeOpacity = 0xaf0000 };

    CDSImage::RasterRef images[ImageCount];
    bool increasing;
    int value;
    int offsets[DigitCount];
    int targetOffsets[DigitCount];
public:
    enum { ClassId = 0x7f5 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    void UpdateDigit(int digit, bool* changed);
    virtual void OnTimer(uint index);
    void SetValue(int number, bool animate);
    CNumCounter();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Render();
    static void* CreateObject();
    CNumCounter(int x, int y, int initialValue);
};

STATIC_ASSERT(sizeof(CNumCounter) == 0xa8);
