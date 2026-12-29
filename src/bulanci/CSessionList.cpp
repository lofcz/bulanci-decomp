#include "CSessionList.h"

// !PROLOGUE BEGIN
#include "CListViewer.h"
#include "CSessionItem.h"
#include "CStaticText.h"
// !PROLOGUE END

// !FUNC 0x0040adc0 BEGIN
/* 40ADC0-40ADF2 00032 */
void CSessionList::CDSApp_BroadcastSyntheticEventToChildren(ushort event, uint sender, uint data) {
    if (event == 0xd0) {
        if (listBox->selected.size)
            defaultButton->CDSView_EnableWidget();
        else
            defaultButton->CDSView_DisableWidget();
    } else {
        CDSView::CDSApp_BroadcastSyntheticEventToChildren(event, sender, data);
    }
}
// !FUNC 0x0040adc0 END

// !FUNC 0x0040c2d0 BEGIN
/* 40C2D0-40C52E 0025E */
CSessionList::CSessionList() { STUB_BODY(); }
// !FUNC 0x0040c2d0 END

// !FUNC 0x0040c530 BEGIN
/* 40C530-40C536 00006 */
char** CSessionList::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b34fc);
}
// !FUNC 0x0040c530 END

// !FUNC 0x0040c550 BEGIN
/* 40C550-40C568 00018 */
// src: REASONED The pick is the first entry in the viewer's selected list.
CSessionItem* CSessionList::CSessionList_GetPick() {
    return listBox->selected.size ? static_cast<CSessionItem*>(listBox->selected.entries[0]) : 0;
}
// !FUNC 0x0040c550 END

// !FUNC 0x0040c570 BEGIN
/* 40C570-40C5C6 00056 */
void CSessionList::CSessionList_SelectBySessionGuid(const GUID& guid) {
    CListViewer* viewer = listBox;
    for (int index = viewer->items.size; index != 0;) {
        CSessionItem* item = static_cast<CSessionItem*>(viewer->items.entries[--index]);
        if (item->sessionGuid == guid) {
            viewer->SetItemSelected(index, true);
            return;
        }
    }
}
// !FUNC 0x0040c570 END

// !FUNC 0x0040c5d0 BEGIN
/* 40C5D0-40C646 00076 */
void CSessionList::SetStatus(CDsString text) {
    statusText->SetLabel(text);
}
// !FUNC 0x0040c5d0 END

// !FUNC 0x0040e980 BEGIN
/* 40E980-40E9E4 00064 */
CSessionList* CSessionList::CreateObject() {
    return new CSessionList;
}
// !FUNC 0x0040e980 END

