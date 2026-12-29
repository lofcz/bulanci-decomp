#include "CStartDialogs.h"
#include "CBulanci.h"
#include "CBlackView.h"
#include "CDSBitmap.h"
#include "CDSClassRegistry.h"

void CAdvertising::ArmDismissTimer(uint delayMs) {
    Scheduler_RegisterEventSlot(DismissTimer, delayMs, EventSlot::TrackTime | EventSlot::Repeat);
}

bool CAdvertising::CAdvertising_Dismiss() {
    PostEvent(CDSEventRecord::Command, CDSEventRecord::Cancel, 0, 0);
    return true;
}

void CAdvertising::OnTimer(uint) {
    CAdvertising_Dismiss();
    Scheduler_SuspendSlot(DismissTimer);
}

void CAdvertising::OnMouseDown(const int* point, ushort buttons) {
    CDSView::OnMouseDown(point, buttons);
    if (!dismissBlocked)
        CAdvertising_Dismiss();
}

bool CAdvertising::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (CWindow::CDSView_OnKeyDown(key, systemKey))
        return true;
    if (dismissBlocked)
        return false;
    return CAdvertising_Dismiss();
}

CAdvertising::CAdvertising()
    : CWindow(ViewRect(0, 0, CBulanci::ScreenWidth, CBulanci::ScreenHeight), false) {
    CDSView_AddChild(new CBlackView(CDSRect(0, 0, CBulanci::ScreenWidth, CBulanci::ScreenHeight)), NULL);
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::MouseDown | CDSEventRecord::Command);
    dismissBlocked = false;
}

ClassRegEntry* CAdvertising::GetObjectClassTable() {
    return &registration;
}

void CAdvertising::LoadSplashImage(uint imageId, uint delayMs) {
    CDSImage::RasterRef image(dsApp->resources->GetResource(imageId, NULL));
    const CDSImage::Point size = image->dimensions;
    CDSView_AddChild(new CDSBitmap((CBulanci::ScreenWidth - size.x) / 2,
                                   (CBulanci::ScreenHeight - size.y) / 2, image), NULL);
    ArmDismissTimer(delayMs);
}

void* __cdecl CAdvertising::CreateObject() {
    return new CAdvertising;
}

ClassRegEntry CAdvertising::registration(CAdvertising::ClassId, &windowClass, CAdvertising::CreateObject);

CDSInterfaceLink CAdvertising::updatedLink(&registration, &updatedInterface,
    CastClassInterface<CAdvertising, IDSUpdated>);
