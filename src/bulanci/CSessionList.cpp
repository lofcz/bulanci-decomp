#include "CSessionList.h"
#include "DialogLayout.h"
#include "CDSClassRegistry.h"
#include "CButton.h"
#include "CDSAudioBank.h"
#include "GameEvent.h"
#include "CDSStaticTexts.h"
#include "CSessionItem.h"
#include "CStaticText.h"
#include "GameResource.h"

void CSessionList::ClearSessions() {
    listBox->ClearContent();
    connectButton->Disable();
}

void CSessionList::OnBroadcast(ushort event, uint sender, uint data) {
    if (event == GameEvent::SelectionChanged) {
        if (listBox->SelectedCount())
            connectButton->Enable();
        else
            connectButton->Disable();
    } else {
        CDSView::OnBroadcast(event, sender, data);
    }
}

CSessionList::CSessionList() : CWindow(ViewRect(0, 0, DialogWidth, 244), true) {
    using namespace DialogLayout;
    typedef CDSImage::Point Point;
    const Point acceptPosition(83, 200);
    statusText = new CStaticText(Point(Margin, Margin), gameTexts[GameText::StartingSearch],
                                 2, GameResource::ButtonFont);
    AddChild(statusText);
    listBox = new CListBox(ViewRect(Margin, 50, DialogWidth - Margin, 180), 280, CListViewer::ByRow);
    AddChild(listBox);

    connectButton = new CButton(acceptPosition, gameTexts[GameText::Connect],
                                CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL);
    AddChild(connectButton);
    AddChild(new CButton(Point(acceptPosition.x + NetworkButtonSpacing, acceptPosition.y),
                         gameTexts[GameText::Cancel], CDSEventRecord::Cancel,
                         false, CDSAudioBank::IconClickSample, NULL));
    connectButton->Disable();

    bounds.MoveTo(NetworkDialogX, 0);
    EnableOptions(CenterVertically);
}

ClassRegEntry* CSessionList::GetObjectClassTable() {
    return &classInfo;
}

CSessionItem* CSessionList::SelectedSession() {
    return listBox->SelectedCount() ? listBox->SelectedItemAt<CSessionItem>(0) : NULL;
}

void CSessionList::SelectSession(const GUID& guid) {
    for (int index = listBox->Count(); index--; ) {
        CSessionItem* item = listBox->ItemAt<CSessionItem>(index);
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

void __cdecl CSessionList::AppendEnumSession(const DPSESSIONDESC2* session, void* context) {
    CSessionList* dialog = static_cast<CSessionList*>(context);
    dialog->listBox->InsertItemAt(new CSessionItem(session));
}

ClassRegEntry CSessionList::classInfo(ClassId, &CWindow::classInfo, CreateObject);
