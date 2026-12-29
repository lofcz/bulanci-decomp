#include "CSessionList.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CButton.h"
#include "CDSAudioBank.h"
#include "GameEvent.h"
#include "CDSStaticTexts.h"
#include "CSessionItem.h"
#include "CStaticText.h"
// !PROLOGUE END

// !FUNC 0x0040a840 BEGIN
void CSessionList::ClearSessions() {
    listBox->ClearContent();
    connectButton->CDSView_DisableWidget();
}
// !FUNC 0x0040a840 END

// !FUNC 0x0040adc0 BEGIN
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
// !FUNC 0x0040adc0 END

// !FUNC 0x0040c2d0 BEGIN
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
// !FUNC 0x0040c2d0 END

// !FUNC 0x0040c530 BEGIN
ClassRegEntry* CSessionList::GetObjectClassTable() {
    return &sessionListClass;
}
// !FUNC 0x0040c530 END

// !FUNC 0x0040c550 BEGIN
CSessionItem* CSessionList::CSessionList_GetPick() {
    return listBox->SelectedCount() ? static_cast<CSessionItem*>(listBox->SelectedItemAt(0)) : 0;
}
// !FUNC 0x0040c550 END

// !FUNC 0x0040c570 BEGIN
void CSessionList::CSessionList_SelectBySessionGuid(const GUID& guid) {
    for (int index = listBox->Count(); index--; ) {
        CSessionItem* item = static_cast<CSessionItem*>(listBox->ItemAt(index));
        if (item->sessionGuid == guid) {
            listBox->SetItemSelected(index, true);
            return;
        }
    }
}
// !FUNC 0x0040c570 END

// !FUNC 0x0040c5d0 BEGIN
void CSessionList::SetStatus(CDsString text) {
    statusText->SetLabel(text);
}
// !FUNC 0x0040c5d0 END

// !FUNC 0x0040e980 BEGIN
void* __cdecl CSessionList::CreateObject() {
    return new CSessionList;
}
// !FUNC 0x0040e980 END

// !FUNC 0x0040f380 BEGIN
void __cdecl CSessionList::AppendEnumSession(const CDSDirectPlay::Session* session, void* context) {
    CSessionList* dialog = static_cast<CSessionList*>(context);
    dialog->listBox->InsertItemAt(new CSessionItem(session));
}
// !FUNC 0x0040f380 END

// !FUNC 0x0047b560 BEGIN
ClassRegEntry sessionListClass(CSessionList::ClassId, &windowClass, CSessionList::CreateObject);
// !FUNC 0x0047b560 END

// !FUNC 0x0047e010 BEGIN
// !FUNC 0x0047e010 END
