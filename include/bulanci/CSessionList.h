#pragma once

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
    void ClearSessions();
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort event, uint sender, uint data);
    CSessionList();
    virtual ClassRegEntry* GetObjectClassTable();

    CSessionItem* CSessionList_GetPick();
    void CSessionList_SelectBySessionGuid(const GUID& guid);
    void SetStatus(CDsString text);
    static void* __cdecl CreateObject();
    static void __cdecl AppendEnumSession(const CDSDirectPlay::Session* session, void* context);
};
STATIC_ASSERT(sizeof(CSessionList) == 0x7c);
