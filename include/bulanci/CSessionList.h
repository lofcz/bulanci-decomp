#ifndef _C_SESSION_LIST
#define _C_SESSION_LIST

#include "CWindow.h"
#include "CListBox.h"
#include "CDsString.h"
#include "CDSDirectPlay.h"
#include <Guiddef.h>

class CButton;

class CSessionList : public CWindow {
    CListBox* listBox;
    CStaticText* statusText;
    CButton* connectButton;

public:
    enum { ClassId = 0x7e3 };

    CListViewer* GetListBox() const { return listBox; }
    // !DECL 0x0040a840 BEGIN
    void ClearSessions();
    // !DECL 0x0040a840 END
    // !DECL 0x0040adc0 BEGIN
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort event, uint sender, uint data);
    // !DECL 0x0040adc0 END
    // !DECL 0x0040c2d0 BEGIN
    CSessionList();
    // !DECL 0x0040c2d0 END
    // !DECL 0x0040c530 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040c530 END

    // !DECL 0x0040c550 BEGIN
    CSessionItem* CSessionList_GetPick();
    // !DECL 0x0040c550 END
    // !DECL 0x0040c570 BEGIN
    void CSessionList_SelectBySessionGuid(const GUID& guid);
    // !DECL 0x0040c570 END
    // !DECL 0x0040c5d0 BEGIN
    void SetStatus(CDsString text);
    // !DECL 0x0040c5d0 END
    // !DECL 0x0040e980 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040e980 END
    // !DECL 0x0040f380 BEGIN
    static void __cdecl AppendEnumSession(const CDSDirectPlay::Session* session, void* context);
    // !DECL 0x0040f380 END
};
STATIC_ASSERT(sizeof(CSessionList) == 0x7c);

#endif
