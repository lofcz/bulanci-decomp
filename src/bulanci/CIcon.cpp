#include "CIcon.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"

ClassRegEntry CIcon::classInfo(ClassId, &CDSView::classInfo, CreateObject);

void CIcon::OnMouseDown(const IDSImage::Point*, ushort buttons) {
    if (buttons == MK_LBUTTON) {
        pressed = true;
        CaptureMouse();
        Invalidate(0, false);
    }
}

void CIcon::OnMouseEnter(const IDSImage::Point*) {
    Invalidate(0, false);
}

void CIcon::OnMouseLeave(const IDSImage::Point*) {
    Invalidate(0, false);
}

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

void CIcon::OnMouseUp(const IDSImage::Point* point, ushort buttons) {
    if ((buttons & MK_LBUTTON) && pressed) {
        pressed = false;
        ReleaseMouseCapture();
        Invalidate(0, false);
        if (HitTest(point)) {
            CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
                CDSAudioPlayer::EffectsChannel, NULL, CDSAudioBank::IconClickSample, 0, NULL, true), false);
            PostEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
        }
    }
}

CIcon::CIcon() {}

ClassRegEntry* CIcon::GetObjectClassTable() {
    return &classInfo;
}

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

void* CIcon::CreateObject() {
    return new CIcon;
}
