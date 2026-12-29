#include "CSessionList.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CButton.h"
#include "CListBox.h"
#include "CListViewer.h"
#include "CDSStaticTexts.h"
#include "CSessionItem.h"
#include "CStaticText.h"
// !PROLOGUE END

// !FUNC 0x0040a840 BEGIN
/* 40A840-40A854 00014 */
void CSessionList::ClearSessions() {
    listBox->ClearContent();
    defaultButton->CDSView_DisableWidget();
}
// !FUNC 0x0040a840 END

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
CSessionList::CSessionList() : CWindow(ViewRect(0, 0, 335, 244), true) {
    statusText = new CStaticText(CDSImage::Point(20, 20), gameTexts[32], 2, 0x100ae);
    CDSView_AddChild(statusText, 0);
    listBox = new CListBox(ViewRect(20, 50, 315, 180), 280, 0);
    CDSView_AddChild(listBox, 0);

    defaultButton = new CButton(CDSImage::Point(83, 200), gameTexts[33], 0x8002, true, 20, 0);
    CDSView_AddChild(defaultButton, 0);
    CDSView_AddChild(new CButton(CDSImage::Point(173, 200), gameTexts[30], 0x8003, false, 20, 0), 0);
    defaultButton->CDSView_DisableWidget();

    const int width = bounds.right - bounds.left;
    const int height = bounds.bottom - bounds.top;
    bounds.SetCorner(width + 300, height);
    bounds.SetOrigin(IDSImage::Point(300, 0));
    EnableOptions(8);
}
// !FUNC 0x0040c2d0 END

// !FUNC 0x0040c530 BEGIN
/* 40C530-40C536 00006 */
ClassRegEntry* CSessionList::GetObjectClassTable() {
    return &sessionListClass;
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
void* __cdecl CSessionList::CreateObject() {
    return new CSessionList;
}
// !FUNC 0x0040e980 END

// !FUNC 0x0040f380 BEGIN
/* 40F380-40F3F2 00072 */
void __cdecl CSessionList::AppendEnumSession(const CDSDirectPlay::Session* session, void* context) {
    CSessionList* dialog = static_cast<CSessionList*>(context);
    dialog->listBox->InsertItemAt(new CSessionItem(session));
}
// !FUNC 0x0040f380 END

// !FUNC 0x0047b560 BEGIN
ClassRegEntry sessionListClass(0x7e3, &windowClass, CSessionList::CreateObject);
// !FUNC 0x0047b560 END

// !FUNC 0x0047e010 BEGIN
// Compiler-generated cleanup for sessionListClass.
// !FUNC 0x0047e010 END
