#include "CAnim.h"
#include "CDSClassRegistry.h"

DS_IMPLEMENT_CLASS(CAnim, CBitmap);
DS_IMPLEMENT_INTERFACE(CAnim, IDSAnim, animLink);

void CAnim::OnShow(bool shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
}

CAnim::CAnim() {
    BindOwner(this);
}

CAnim::CAnim(int x, int y, IDSVideoSource* source, int flags) : IDSAnim(source, flags) {
    bounds.SetOrigin(x, y);
    BindOwner(this);
}

void CAnim::QueuePlayback(CDynPtrArray* entries) {
    if (!player.IsSuspended())
        PauseEntry::Append(entries, &player);
}
