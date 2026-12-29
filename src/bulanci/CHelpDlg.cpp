#include "CHelpDlg.h"
#include "CDSClassRegistry.h"
#include "CHelpView.h"
#include "CDSApp.h"
#include "CDSStrmResInfo.h"
#include "CIcon.h"
#include "GameEvent.h"

using namespace PageNavigation;

// !FUNC 0x0047bea0 BEGIN
ClassRegEntry helpDlgClass(CHelpDlg::ClassId, &windowClass, CHelpDlg::CreateObject);
// !FUNC 0x0047bea0 END

// !FUNC 0x0047e340 BEGIN
// !FUNC 0x0047e340 END

// !FUNC 0x00421c10 BEGIN
void CHelpDlg::LoadHelpPage(int index) {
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
        script.Reset(static_cast<CHelpScript*>(resources->GetResource(
            reinterpret_cast<uint>(pages[index]), 0)));
        script->Detach();

        pageView = new CHelpView;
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
// !FUNC 0x00421c10 END

// !FUNC 0x00421dd0 BEGIN
void CHelpDlg::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::FirstPage:
        LoadHelpPage(0);
        break;
    case GameEvent::PreviousPage:
        LoadHelpPage(pageIndex - 1);
        break;
    case GameEvent::NextPage:
        LoadHelpPage(pageIndex + 1);
        break;
    case GameEvent::LastPage:
        LoadHelpPage(pages.size - 1);
        break;
    default:
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x00421dd0 END

// !FUNC 0x00421e40 BEGIN
CHelpDlg::CHelpDlg() : CWindow(ViewRect(231, 36, 762, 569), false) {
    pageIndex = NoPage;
    pageView = 0;

    IDSStorage* resources = dsApp->resources;
    int count = resources->GetCount();
    for (int i = 0; i < count;) {
        const CDSResInfo* info = resources->GetEntry(i++);
        if (info->GetType() == CHelpScript::ClassId)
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

    LoadHelpPage(0);
}
// !FUNC 0x00421e40 END

// !FUNC 0x004220a0 BEGIN
ClassRegEntry* CHelpDlg::GetObjectClassTable() {
    return &helpDlgClass;
}
// !FUNC 0x004220a0 END

// !FUNC 0x004220b0 BEGIN
// !FUNC 0x004220b0 END

// !FUNC 0x004220c0 BEGIN
// !FUNC 0x004220c0 END

// !FUNC 0x004220d0 BEGIN
// !FUNC 0x004220d0 END

// !FUNC 0x004220e0 BEGIN
CHelpDlg::~CHelpDlg() {
    script.Clear();
}
// !FUNC 0x004220e0 END

// !FUNC 0x004222f0 BEGIN
// !FUNC 0x004222f0 END

// !FUNC 0x00422280 BEGIN
void* CHelpDlg::CreateObject() {
    return new CHelpDlg;
}
// !FUNC 0x00422280 END

