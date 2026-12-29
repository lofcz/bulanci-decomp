#include "CHelpDlg.h"
#include "CDSClassRegistry.h"
#include "CHelpView.h"
#include "CDSApp.h"
#include "CDSStrmResInfo.h"
#include "GameEvent.h"

using namespace PageNavigation;

ClassRegEntry CHelpDlg::classInfo(ClassId, &CWindow::classInfo, CreateObject);

void CHelpDlg::LoadHelpPage(int index) {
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

        pageView = new CHelpView;
        script->SetPageView(pageView);
        int argument = 1;
        script->CallExport(BuildPage, 1, &argument);
        AddChild(pageView, navigation[First]);
    }

    navigation.DisableAll();
    navigation.EnableAvailable(pageIndex, pages);
}

void CHelpDlg::OnCommand(ushort message, uint first, uint second) {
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
        LoadHelpPage(pages.Count() - 1);
        break;
    default:
        CDSView::OnCommand(message, first, second);
    }
}

CHelpDlg::CHelpDlg() : CWindow(PanelBounds(), false) {
    pageIndex = NoPage;
    pageView = 0;

    IDSStorage* resources = dsApp->resources;
    int count = resources->GetCount();
    for (int i = 0; i < count;) {
        const CDSResInfo* info = resources->GetEntry(i++);
        pages.AddIfPage(info);
    }

    navigation.Add(this, First, new CIcon(ButtonPosition(FirstX), GameEvent::FirstPage, firstPageImages));
    navigation.Add(
        this, Previous, new CIcon(ButtonPosition(PreviousX), GameEvent::PreviousPage, previousPageImages));
    navigation.Add(this, Next, new CIcon(ButtonPosition(NextX), GameEvent::NextPage, nextPageImages));
    navigation.Add(this, Last, new CIcon(ButtonPosition(LastX), GameEvent::LastPage, lastPageImages));

    LoadHelpPage(0);
}

ClassRegEntry* CHelpDlg::GetObjectClassTable() {
    return &classInfo;
}

CHelpDlg::~CHelpDlg() {
    script.Clear();
}

void* CHelpDlg::CreateObject() {
    return new CHelpDlg;
}
