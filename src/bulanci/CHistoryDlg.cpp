#include "CHistoryDlg.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSStrmResInfo.h"
#include "CHistoryView.h"
#include "GameEvent.h"

using namespace PageNavigation;

void CHistoryDlg::LoadHistoryPage(int index) {
    index = pages.ClampIndex(index);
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
        script.Reset(pages.Load(resources, index));
        script->Detach();

        pageView = new CHistoryView;
        script->SetPageView(pageView);
        int argument = 1;
        script->CallExport(BuildPage, 1, &argument);
        AddChild(pageView, navigation[First]);
    }

    navigation.DisableAll();
    if (pageIndex > 0)
        navigation.EnableBack();
    if (pageIndex >= 0 && pageIndex + 1 < pages.Count())
        navigation.EnableForward();
}

void CHistoryDlg::OnCommand(ushort message, uint first, uint second) {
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
        LoadHistoryPage(pages.Count() - 1);
        break;
    default:
        CDSView::OnCommand(message, first, second);
    }
}

CHistoryDlg::CHistoryDlg() : CWindow(ViewRect(231, 36, 762, 569), false) {
    pageIndex = NoPage;
    pageView = 0;

    IDSStorage* resources = dsApp->resources;
    int count = resources->GetCount();
    for (int i = 0; i < count;) {
        const CDSResInfo* info = resources->GetEntry(i++);
        pages.AddIfPage(info);
    }

    navigation.Add(
        this, First, new CIcon(CDSImage::Point(FirstX, ButtonY), GameEvent::FirstPage, firstPageImages));
    navigation.Add(
        this, Previous,
        new CIcon(CDSImage::Point(PreviousX, ButtonY), GameEvent::PreviousPage, previousPageImages));
    navigation.Add(
        this, Next, new CIcon(CDSImage::Point(NextX, ButtonY), GameEvent::NextPage, nextPageImages));
    navigation.Add(
        this, Last, new CIcon(CDSImage::Point(LastX, ButtonY), GameEvent::LastPage, lastPageImages));
}

ClassRegEntry* CHistoryDlg::GetObjectClassTable() {
    return &classInfo;
}

CHistoryDlg::~CHistoryDlg() {
    script.Clear();
}

void* __cdecl CHistoryDlg::CreateObject() {
    return new CHistoryDlg;
}

ClassRegEntry CHistoryDlg::classInfo(ClassId, &CWindow::classInfo, CreateObject);
