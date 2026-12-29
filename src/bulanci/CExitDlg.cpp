#include "CExitDlg.h"
#include "CAnim.h"
#include "IDSStream.h"
#include "CDSFlxFile.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDsString.h"
#include "CDSApp.h"
#include "CButton.h"
#include "CStaticText.h"

// !FUNC 0x0047b8c0 BEGIN
ClassRegEntry exitDlgClass(CExitDlg::ClassId, &windowClass, CExitDlg::CreateObject);
// !FUNC 0x0047b8c0 END

// !FUNC 0x0047e130 BEGIN
// !FUNC 0x0047e130 END

// !FUNC 0x0040b290 BEGIN
void CExitDlg::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message == CDSEventRecord::Quit) {
        if (animation)
            animation->SetTimelineActive(false);
        parent->PostEvent(CDSEventRecord::Command, message, 0, 0);
    } else {
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x0040b290 END

// !FUNC 0x00411b50 BEGIN
CExitDlg::CExitDlg() : CWindow(ViewRect(221, 24, 762, 569), false) {
    IDSStorage* resources = dsApp->resources;
    animation = NULL;
    reserved[0] = 0;
    reserved[1] = 0;

    const int flags = IDSAnim::PlayOnShow | IDSAnim::Repeat;
    CDSStreamReference<IDSVideoSource> sequence;
    CDSView_AddChild(new CAnim(194, 22,
        sequence.Attach(resources->GetResource(UpperAnimation, NULL), videoSourceInterface), flags), NULL);
    sequence.Clear();
    CDSView_AddChild(new CAnim(313, 282,
        sequence.Attach(resources->GetResource(LowerAnimation, NULL), videoSourceInterface), flags), NULL);

    CDSView_AddChild(new CStaticText(IDSImage::Point(40, 72), gameTexts[GameText::AboutGame],
                                    2, CStaticText::DefaultFont), NULL);
    CDSView_AddChild(new CButton(IDSImage::Point(49, 492), gameTexts[GameText::EndGame],
                                CDSEventRecord::Quit, true, CButton::Silent, NULL), NULL);
}
// !FUNC 0x00411b50 END

// !FUNC 0x00411de0 BEGIN
ClassRegEntry* CExitDlg::GetObjectClassTable() {
    return &exitDlgClass;
}
// !FUNC 0x00411de0 END

// !FUNC 0x004120f0 BEGIN
void* CExitDlg::CreateObject() {
    return new CExitDlg;
}
// !FUNC 0x004120f0 END
