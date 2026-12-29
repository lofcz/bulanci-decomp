#include "CExitDlg.h"
#include "CAnim.h"
#include "CDSFlxFile.h"
#include "CDsString.h"
#include "CDSApp.h"
#include "CButton.h"
#include "CStaticText.h"

namespace {
    struct SequenceRef {
        IDSInterface* value;
        SequenceRef() : value(0) {}
        ~SequenceRef() { if (value) value->Release(); }
        IDSVideoSource* Lookup(IDSStorage* resources, uint id) {
            CDSRegisteredObject* object = resources->GetResource(id, 0);
            if (object)
                value = object->CheckedCast(*reinterpret_cast<const uint*>(&DAT_004b8370));
            return static_cast<IDSVideoSource*>(value);
        }
        void Clear() {
            if (value)
                value->Release();
            value = 0;
        }
    };
}
#include "CDSClassRegistry.h"

// !FUNC 0x0047b8c0 BEGIN
ClassRegEntry exitDlgClass(0x806, reinterpret_cast<ClassRegEntry*>(&DAT_004b335c), CExitDlg::CreateObject);
// !FUNC 0x0047b8c0 END

// !FUNC 0x0047e130 BEGIN
// Compiler-generated cleanup for exitDlgClass.
// !FUNC 0x0047e130 END

// !FUNC 0x0040b290 BEGIN
/* 40B290-40B2E4 00054 */
void CExitDlg::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message == 0x8004) {
        if (animation)
            animation->SetTimelineActive(0);
        parent->PostEvent(0x100, message, 0, 0);
    } else {
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x0040b290 END

// !FUNC 0x00411b50 BEGIN
/* 411B50-411DD3 00283 */
CExitDlg::CExitDlg() : CWindow(ViewRect(221, 24, 762, 569), false) {
    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    animation = 0;
    field74 = 0;
    field78 = 0;
    SequenceRef sequence;
    CDSView_AddChild(new CAnim(194, 22, sequence.Lookup(resources, 0x10131), 3), 0);
    sequence.Clear();
    CDSView_AddChild(new CAnim(313, 282, sequence.Lookup(resources, 0x10132), 3), 0);
    CDSView_AddChild(new CStaticText(CDSImage::Point(40, 72), PTR_PTR_004afbbc[78], 2, 0x100af), 0);
    CDSView_AddChild(new CButton(CDSImage::Point(49, 492), PTR_PTR_004afbbc[83], 0x8004, true, -1, 0), 0);
}
// !FUNC 0x00411b50 END

// !FUNC 0x00411de0 BEGIN
/* 411DE0-411DE6 00006 */
char** CExitDlg::GetObjectClassTable() {
    return reinterpret_cast<char**>(&exitDlgClass);
}
// !FUNC 0x00411de0 END

// !FUNC 0x004120f0 BEGIN
/* 4120F0-412154 00064 */
void* CExitDlg::CreateObject() {
    return new CExitDlg;
}
// !FUNC 0x004120f0 END
