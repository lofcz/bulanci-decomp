#include "CHistoryDlg.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSStrmResInfo.h"
#include "CIcon.h"
#include "CHistoryView.h"
#include "GameEvent.h"

using namespace PageNavigation;

void CHistoryDlg::LoadHistoryPage(int index) {
    if (index < 0)
        index = 0;
    if (index >= pages.size)
        index = pages.size - 1;
    if (index == pageIndex)
        return;

    if (pageView) {
        DetachChild(pageView);
        pageView->ReleaseObject();
        script.Clear();
    }
    if (index != NoPage) {
        pageIndex = index;
        IDSStorage* resources = dsApp->resources;
        script.Reset(static_cast<CHistoryScript*>(resources->GetResource(
            reinterpret_cast<uint>(pages[index]), 0)));
        script->Detach();

        pageView = new CHistoryView;
        script->SetBoundParentView(pageView);
        int argument = 1;
        script->CallExport(BuildPage, 1, &argument);
        CDSView_AddChild(pageView, navigation[First]);
    }

    for (int i = ButtonCount; i; )
        navigation[--i]->CDSView_DisableWidget();
    if (pageIndex > 0) {
        navigation[First]->CDSView_EnableWidget();
        navigation[Previous]->CDSView_EnableWidget();
    }
    if (pageIndex >= 0 && pageIndex + 1 < pages.size) {
        navigation[Next]->CDSView_EnableWidget();
        navigation[Last]->CDSView_EnableWidget();
    }
}

void CHistoryDlg::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::FirstPage:
        LoadHistoryPage(0);
        break;
    case GameEvent::PreviousPage:
        LoadHistoryPage(pageIndex - 1);
        break;
    case GameEvent::NextPage:
        LoadHistoryPage(pageIndex + 1);
        break;
    case GameEvent::LastPage:
        LoadHistoryPage(pages.size - 1);
        break;
    default:
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}

CHistoryDlg::CHistoryDlg() : CWindow(ViewRect(231, 36, 762, 569), false) {
    pageIndex = NoPage;
    pageView = 0;

    IDSStorage* resources = dsApp->resources;
    int count = resources->GetCount();
    for (int i = 0; i < count;) {
        const CDSResInfo* info = resources->GetEntry(i++);
        if (info->GetType() == CHistoryScript::ClassId)
            pages.Insert(info->GetKey(), 0, true);
    }

    navigation[First] = new CIcon(
        CDSImage::Point(39, ButtonY), GameEvent::FirstPage, firstPageImages);
    CDSView_AddChild(navigation[First], 0);
    navigation[Previous] = new CIcon(
        CDSImage::Point(56, ButtonY), GameEvent::PreviousPage, previousPageImages);
    CDSView_AddChild(navigation[Previous], 0);
    navigation[Next] = new CIcon(
        CDSImage::Point(72, ButtonY), GameEvent::NextPage, nextPageImages);
    CDSView_AddChild(navigation[Next], 0);
    navigation[Last] = new CIcon(
        CDSImage::Point(91, ButtonY), GameEvent::LastPage, lastPageImages);
    CDSView_AddChild(navigation[Last], 0);
}

ClassRegEntry* CHistoryDlg::GetObjectClassTable() {
    return &historyDialogClass;
}

CHistoryDlg::~CHistoryDlg() {
    script.Clear();
}

void* __cdecl CHistoryDlg::CreateObject() {
    return new CHistoryDlg;
}

ClassRegEntry historyDialogClass(CHistoryDlg::ClassId, &windowClass, CHistoryDlg::CreateObject);
