#include "CIcon.h"
#include "CDSClassRegistry.h"
#include "_Globals.h"
#include "CDSApp.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"

// !FUNC 0x0047b320 BEGIN
ClassRegEntry iconClass(CIcon::ClassId, &viewClass, CIcon::CreateObject);
// !FUNC 0x0047b320 END

// !FUNC 0x0047df50 BEGIN
// !FUNC 0x0047df50 END

// !FUNC 0x00403070 BEGIN
void CIcon::OnMouseDown(const int*, ushort buttons) {
    if (buttons == MK_LBUTTON) {
        pressed = true;
        ClaimModalFocusOnPress();
        Invalidate(0, false);
    }
}
// !FUNC 0x00403070 END

// !FUNC 0x004030a0 BEGIN
void CIcon::OnMouseEnter(const int*) {
    Invalidate(0, false);
}

void CIcon::OnMouseLeave(const int*) {
    Invalidate(0, false);
}
// !FUNC 0x004030a0 END

// !FUNC 0x00403e40 BEGIN
void CIcon::Render() {
    IDSImage* image = states[Normal];
    if (!(viewFlags & Disabled)) {
        if (viewFlags & MouseOver)
            image = states[Hover];
        if (pressed)
            image = states[Pressed];
    } else {
        image->opacity = DisabledOpacity;
    }

    dsApp->GetBackBuffer()->BlitDispatch(&screenBounds, image, NULL, NULL);
    if (viewFlags & Disabled)
        image->opacity = FullOpacity;
}
// !FUNC 0x00403e40 END

// !FUNC 0x00403ea0 BEGIN
void CIcon::OnMouseUp(const int* point, ushort buttons) {
    if ((buttons & MK_LBUTTON) && pressed) {
        pressed = false;
        CDSView_OnMouseUpModalInputRefresh();
        Invalidate(0, false);
        if (HitTest(point)) {
            CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
                CDSAudioPlayer::EffectsChannel, NULL, CDSAudioBank::IconClickSample, 0, NULL, true), false);
            PostEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
        }
    }
}
// !FUNC 0x00403ea0 END

// !FUNC 0x004049e0 BEGIN
CIcon::CIcon() {}
// !FUNC 0x004049e0 END

// !FUNC 0x00404a60 BEGIN
ClassRegEntry* CIcon::GetObjectClassTable() {
    return &iconClass;
}
// !FUNC 0x00404a60 END

// !FUNC 0x00404a70 BEGIN
// !FUNC 0x00404a70 END

// !FUNC 0x00404a80 BEGIN
// !FUNC 0x00404a80 END

// !FUNC 0x00404a90 BEGIN
// !FUNC 0x00404a90 END

// !FUNC 0x00404aa0 BEGIN
// !FUNC 0x00404aa0 END

// !FUNC 0x004065e0 BEGIN
// !FUNC 0x004065e0 END

// !FUNC 0x004086e0 BEGIN
CIcon::CIcon(IDSImage::Point origin, ushort message, const uint* imageIds) {
    bounds.SetOrigin(origin);
    command = message;
    IDSStorage* resources = dsApp->resources;
    for (int i = 0; i < StateCount; ++i) {
        states[i].AssignResource(resources->GetResource(imageIds[i], NULL));
        if (i == Normal)
            bounds.SetSize(states[Normal]->dimensions);
    }
    EnableEvents(CDSEventRecord::MouseMove | CDSEventRecord::MouseDown | CDSEventRecord::MouseUp);
    pressed = false;
}
// !FUNC 0x004086e0 END

// !FUNC 0x00409010 BEGIN
// !FUNC 0x00409010 END

// !FUNC 0x00406570 BEGIN
void* CIcon::CreateObject() {
    return new CIcon;
}
// !FUNC 0x00406570 END

