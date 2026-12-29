#ifndef BULANCI_CKEYBSHOW_H
#define BULANCI_CKEYBSHOW_H

#include "CWindow.h"
#include "CDsString.h"

class CKeybShow : public CWindow {
    // !DECL 0x004224a0 BEGIN
    static CDsString BindingLabel(uchar scanCode);
    // !DECL 0x004224a0 END
public:
    enum { ClassId = 0x7e9 };

    CKeybShow() {}
    // !DECL 0x0040f7d0 BEGIN
    explicit CKeybShow(uchar* bindings);
    // !DECL 0x0040f7d0 END
    // !DECL 0x0040bbf0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040bbf0 END
    // !DECL 0x0040edb0 BEGIN
    static void* CreateObject();
    // !DECL 0x0040edb0 END
};
STATIC_ASSERT(sizeof(CKeybShow) == 0x70);

#endif
