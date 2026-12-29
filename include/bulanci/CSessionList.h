#pragma once

#include "CWindow.h"
#include "CListBox.h"
#include "CDsString.h"
#include "DirectPlay.h"
#include <Guiddef.h>

class CButton;
class CSessionItem;

class CSessionList : public CWindow {
    enum { DialogWidth = 335 };
    CListBox* listBox;
    CStaticText* statusText;
    CButton* connectButton;
public:
    enum { ClassId = 0x7e3 };
    static ClassRegEntry classInfo;

    CListViewer* GetListBox() const { return listBox; }
    void ClearSessions();
    virtual void OnBroadcast(ushort event, uint sender, uint data);
    CSessionList();
    virtual ClassRegEntry* GetObjectClassTable();

    CSessionItem* SelectedSession();
    void SelectSession(const GUID& guid);
    void SetStatus(CDsString text);
    static void* __cdecl CreateObject();
    static void __cdecl AppendEnumSession(const DPSESSIONDESC2* session, void* context);
};
STATIC_ASSERT(sizeof(CSessionList) == 0x7c);
