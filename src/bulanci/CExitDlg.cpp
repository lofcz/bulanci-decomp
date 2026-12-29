#include "CExitDlg.h"
#include "DialogLayout.h"
#include "GameResource.h"
#include "CAnim.h"
#include "IDSStream.h"
#include "IDSVideoSource.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDsString.h"
#include "CDSApp.h"
#include "CButton.h"
#include "CStaticText.h"

ClassRegEntry CExitDlg::classInfo(ClassId, &CWindow::classInfo, CreateObject);

void CExitDlg::OnCommand(ushort message, uint first, uint second) {
    if (message == CDSEventRecord::Quit) {
        if (animation)
            animation->Play(false);
        parent->PostEvent(CDSEventRecord::Command, message, 0, 0);
    } else {
        CDSView::OnCommand(message, first, second);
    }
}

CExitDlg::CExitDlg()
    : CWindow(ViewRect(PanelLeft, PanelTop, DialogLayout::PanelRight, DialogLayout::PanelBottom), false) {
    using namespace DialogLayout;
    IDSStorage* resources = dsApp->resources;
    animation = NULL;
    reserved = 0;
    startsLeftLabel = NULL;

    const int flags = IDSAnim::PlayOnShow | IDSAnim::Repeat;
    CDSReference<IDSVideoSource> sequence;
    AddChild(new CAnim(
        194, 22,
        sequence.Attach(
            resources->GetResource(GameResource::ExitUpperAnimation, NULL), IDSVideoSource::interfaceInfo),
        flags));
    sequence.Clear();
    AddChild(new CAnim(
        313, 282,
        sequence.Attach(
            resources->GetResource(GameResource::ExitLowerAnimation, NULL), IDSVideoSource::interfaceInfo),
        flags));

    AddChild(new CStaticText(
        IDSImage::Point(40, 72), gameTexts[GameText::AboutGame], 2, GameResource::DefaultFont));
    AddChild(new CButton(IDSImage::Point(MenuButtonX - PanelLeft, MenuButtonY - PanelTop),
                         gameTexts[GameText::EndGame], CDSEventRecord::Quit, true, CButton::Silent, NULL));
}

ClassRegEntry* CExitDlg::GetObjectClassTable() {
    return &classInfo;
}

void* CExitDlg::CreateObject() {
    return new CExitDlg;
}
