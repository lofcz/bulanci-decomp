#include "CAnim.h"
#include "CDSClassRegistry.h"

ClassRegEntry CAnim::classInfo(ClassId, &CBitmap::classInfo, CreateObject);

CDSInterfaceLink CAnim::animLink(&classInfo, &IDSAnim::interfaceInfo,
    CastClassInterface<CAnim, IDSAnim>);

void CAnim::OnShow(bool shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
}

CAnim::CAnim() {
    BindOwner(this);
}

ClassRegEntry* CAnim::GetObjectClassTable() {
    return &classInfo;
}

CAnim::CAnim(int x, int y, IDSVideoSource* source, int flags) : IDSAnim(source, flags) {
    bounds.SetOrigin(x, y);
    BindOwner(this);
}

void CAnim::QueuePlayback(CDynPtrArray* entries) {
    if (!player.IsSuspended())
        PauseEntry::Append(entries, &player);
}

void* CAnim::CreateObject() {
    return new CAnim;
}
