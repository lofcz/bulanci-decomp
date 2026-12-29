#include "CStartDialogs.h"
#include "CBulanci.h"
#include "CBlackView.h"
#include "CDSBitmap.h"
#include "CDSClassRegistry.h"

void CAdvertising::ArmDismissTimer(uint delayMs) {
    RegisterEventSlot(DismissTimer, delayMs, EventSlot::Periodic);
}

bool CAdvertising::Dismiss() {
    PostEvent(CDSEventRecord::Command, CDSEventRecord::Cancel, 0, 0);
    return true;
}

void CAdvertising::OnTimer(uint) {
    Dismiss();
    SuspendSlot(DismissTimer);
}

void CAdvertising::OnMouseDown(const IDSImage::Point* point, ushort buttons) {
    CDSView::OnMouseDown(point, buttons);
    if (!dismissBlocked)
        Dismiss();
}

bool CAdvertising::OnKeyDown(uchar key, bool systemKey) {
    if (CWindow::OnKeyDown(key, systemKey))
        return true;
    if (dismissBlocked)
        return false;
    return Dismiss();
}

CAdvertising::CAdvertising() : CWindow(ViewRect(0, 0, CBulanci::ScreenWidth, CBulanci::ScreenHeight), false) {
    AddChild(new CBlackView(CDSRect(0, 0, CBulanci::ScreenWidth, CBulanci::ScreenHeight)));
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::MouseDown | CDSEventRecord::Command);
    dismissBlocked = false;
}

void CAdvertising::LoadSplashImage(uint imageId, uint delayMs) {
    CDSImage::RasterRef image(dsApp->resources->GetResource(imageId, NULL));
    const CDSImage::Point size = image->dimensions;
    AddChild(
        new CDSBitmap((CBulanci::ScreenWidth - size.x) / 2, (CBulanci::ScreenHeight - size.y) / 2, image));
    ArmDismissTimer(delayMs);
}

DS_IMPLEMENT_CLASS(CAdvertising, CWindow);
DS_IMPLEMENT_INTERFACE(CAdvertising, IDSUpdated, updatedLink);
