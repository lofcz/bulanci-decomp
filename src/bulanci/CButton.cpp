#include "CControls.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "GameResource.h"
#include "GameSound.h"

uint CButton::defaultImageKeys[ImageCount] = {
    GameResource::ButtonNormal, GameResource::ButtonHover, GameResource::ButtonPressed
};

DS_IMPLEMENT_CLASS(CButton, CDSView);

void CButton::OnMouseEnter(const IDSImage::Point*) {
    Invalidate(0, false);
}

void CButton::OnMouseLeave(const IDSImage::Point*) {
    Invalidate(0, false);
}

void CButton::PlayClickSound() {
    if (clickSound != Silent) {
        GameSound::PlayAndRelease(GameSound::CreateCue(clickSound));
    }
}

void CButton::OnMouseDown(const IDSImage::Point*, ushort buttons) {
    if (buttons == MK_LBUTTON && AcquireKeyboardFocus()) {
        pressed = true;
        PlayClickSound();
        CaptureMouse();
        Invalidate(0, false);
    }
}

void CButton::OnMouseUp(const IDSImage::Point* point, ushort buttons) {
    if ((buttons & MK_LBUTTON) && pressed) {
        pressed = false;
        ReleaseMouseCapture();
        Invalidate(0, false);
        if (HitTest(point))
            PostEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
    }
}

bool CButton::OnKeyDown(uchar key, bool systemKey) {
    if (pressed || systemKey || (dsApp->GetKeyState(VK_CONTROL) & CDSApp::AnyKeyDown))
        return false;
    switch (key) {
    case VK_RETURN:
        PostEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
        PlayClickSound();
        return true;
    case VK_LEFT:
    case VK_UP:
        static_cast<CWindow*>(parent)->FocusSibling(false);
        return true;
    case VK_RIGHT:
    case VK_DOWN:
        static_cast<CWindow*>(parent)->FocusSibling(true);
        return true;
    }
    return false;
}

void CButton::OnEvent(ushort message, uint, uint) {
    if (!pressed && message == CDSEventRecord::DefaultAction && defaultButton &&
        (viewFlags & (Visible | Disabled)) == Visible) {
        PostEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
        PlayClickSound();
    }
}

CButton::CButton() {}

CButton::~CButton() {}

CButton::CButton(CDSImage::Point location, CDsString caption, ushort commandId, bool isDefault, int sound,
                 const uint* imageResources) {
    IDSStorage* catalog = dsApp->resources;
    const uint* imageKeys = imageResources ? imageResources : defaultImageKeys;
    for (int i = 0; i < ImageCount; ++i)
        images[i].AssignResource(catalog->GetResource(imageKeys[i], NULL));
    font.Reset(catalog->GetResourceAs<CDSFont>(GameResource::ButtonFont));
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = CDSFont::TextStyle::Center | CDSFont::TextStyle::Middle;
    style.SetSpacing(1, 0);
    style.colors = CStaticText::defaultColors;
    bounds.SetOrigin(location);
    const CDSImage::Point& size = images[NormalImage]->dimensions;
    bounds.SetSize(CDSImage::Point(size.x, size.y));
    label = caption;
    command = commandId;
    defaultButton = isDefault;
    pressed = false;
    clickSound = sound;
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::MouseMove | CDSEventRecord::MouseDown |
                 CDSEventRecord::MouseUp | CDSEventRecord::Notify);
    EnableOptions(Focusable);
}
