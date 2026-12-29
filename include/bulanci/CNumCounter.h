#ifndef BULANCI_CNUMCOUNTER_H
#define BULANCI_CNUMCOUNTER_H

#include "CDSView.h"
#include "CDSUpdatedItem.h"
#include "CDSImage.h"

class CNumCounter : public CDSView, public IDSUpdated {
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
    enum { ClassId = 0x7f5, DigitStripResource = 0x10076, DigitFrameResource = 0x10021 };

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x00427020 BEGIN
    void UpdateDigit(int digit, bool* changed);
    // !DECL 0x00427020 END
    // !DECL 0x004270a0 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x004270a0 END
    // !DECL 0x00427100 BEGIN
    void SetValue(int number, bool animate);
    // !DECL 0x00427100 END
    // !DECL 0x00427340 BEGIN
    CNumCounter();
    // !DECL 0x00427340 END
    // !DECL 0x004273e0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004273e0 END
    // !DECL 0x004273f0 BEGIN
    // !DECL 0x004273f0 END
    // !DECL 0x00427400 BEGIN
    // !DECL 0x00427400 END
    // !DECL 0x00427410 BEGIN
    // !DECL 0x00427410 END
    // !DECL 0x00427420 BEGIN
    // !DECL 0x00427420 END
    // !DECL 0x00427430 BEGIN
    // !DECL 0x00427430 END
    // !DECL 0x00427740 BEGIN
    virtual void Render();
    // !DECL 0x00427740 END
    // !DECL 0x00427a80 BEGIN
    static void* CreateObject();
    // !DECL 0x00427a80 END
    // !DECL 0x00427af0 BEGIN
    // !DECL 0x00427af0 END
    // !DECL 0x00427f70 BEGIN
    CNumCounter(int x, int y, int initialValue);
    // !DECL 0x00427f70 END
};

STATIC_ASSERT(sizeof(CNumCounter) == 0xa8);

#endif
