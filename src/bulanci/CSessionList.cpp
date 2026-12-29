#include "CSessionList.h"
#include "CDSClassRegistry.h"
#include "CButton.h"
#include "CDSAudioBank.h"
#include "GameEvent.h"
#include "CDSStaticTexts.h"
#include "CSessionItem.h"
#include "CStaticText.h"

void CSessionList::ClearSessions() {
    listBox->ClearContent();
    connectButton->CDSView_DisableWidget();
}

void CSessionList::CDSApp_BroadcastSyntheticEventToChildren(ushort event, uint sender, uint data) {
    if (event == GameEvent::SelectionChanged) {
        if (listBox->SelectedCount())
            connectButton->CDSView_EnableWidget();
        else
            connectButton->CDSView_DisableWidget();
    } else {
        CDSView::CDSApp_BroadcastSyntheticEventToChildren(event, sender, data);
    }
}

CSessionList::CSessionList() : CWindow(ViewRect(0, 0, 335, 244), true) {
    statusText = new CStaticText(CDSImage::Point(20, 20), gameTexts[GameText::StartingSearch],
                                 2, CStaticText::ButtonFont);
    CDSView_AddChild(statusText, 0);
    listBox = new CListBox(ViewRect(20, 50, 315, 180), 280, CListViewer::ByRow);
    CDSView_AddChild(listBox, 0);

    connectButton = new CButton(CDSImage::Point(83, 200), gameTexts[GameText::Connect],
                                CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL);
    CDSView_AddChild(connectButton, 0);
    CDSView_AddChild(new CButton(CDSImage::Point(173, 200), gameTexts[GameText::Cancel],
                                CDSEventRecord::Cancel, false, CDSAudioBank::IconClickSample, NULL), 0);
    connectButton->CDSView_DisableWidget();

    bounds.MoveTo(300, 0);
    EnableOptions(CenterVertically);
}

ClassRegEntry* CSessionList::GetObjectClassTable() {
    return &sessionListClass;
}

CSessionItem* CSessionList::CSessionList_GetPick() {
    return listBox->SelectedCount() ? static_cast<CSessionItem*>(listBox->SelectedItemAt(0)) : 0;
}

void CSessionList::CSessionList_SelectBySessionGuid(const GUID& guid) {
    for (int index = listBox->Count(); index--; ) {
        CSessionItem* item = static_cast<CSessionItem*>(listBox->ItemAt(index));
        if (item->sessionGuid == guid) {
            listBox->SetItemSelected(index, true);
            return;
        }
    }
}

void CSessionList::SetStatus(CDsString text) {
    statusText->SetLabel(text);
}

void* __cdecl CSessionList::CreateObject() {
    return new CSessionList;
}

void __cdecl CSessionList::AppendEnumSession(const CDSDirectPlay::Session* session, void* context) {
    CSessionList* dialog = static_cast<CSessionList*>(context);
    dialog->listBox->InsertItemAt(new CSessionItem(session));
}

ClassRegEntry sessionListClass(CSessionList::ClassId, &windowClass, CSessionList::CreateObject);
