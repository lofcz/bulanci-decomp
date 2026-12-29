#ifndef BULANCI_C_HISTORY_VIEW_H
#define BULANCI_C_HISTORY_VIEW_H

#include "CDSView.h"

class CHistoryView : public CDSView {
public:
    enum { ClassId = 0x80f };

    // !DECL 0x00422f00 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00422f00 END
    // !DECL 0x00422670 BEGIN
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
    // !DECL 0x00422670 END
    // !DECL 0x00422a70 BEGIN
    CHistoryView();
    // !DECL 0x00422a70 END
    // !DECL 0x00422ad0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00422ad0 END
};
STATIC_ASSERT(sizeof(CHistoryView) == 0x68);

#endif
