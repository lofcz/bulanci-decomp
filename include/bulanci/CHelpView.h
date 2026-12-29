#ifndef BULANCI_C_HELP_VIEW_H
#define BULANCI_C_HELP_VIEW_H

#include "CDSView.h"

class CHelpView : public CDSView {
public:
    enum { ClassId = 0x81d };

    // !DECL 0x004215b0 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x004215b0 END
    // !DECL 0x004218a0 BEGIN
    CHelpView();
    // !DECL 0x004218a0 END
    // !DECL 0x00421900 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00421900 END
    // !DECL 0x00421910 BEGIN
    // !DECL 0x00421910 END
    // !DECL 0x00421ba0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00421ba0 END
};
STATIC_ASSERT(sizeof(CHelpView) == 0x68);

#endif
