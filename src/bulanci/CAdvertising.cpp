#include "CStartDialogs.h"
#include "CBulanci.h"
#include "CBlackView.h"
#include "CDSBitmap.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0040aca0 BEGIN
void CAdvertising::ArmDismissTimer(uint delayMs) {
    Scheduler_RegisterEventSlot(DismissTimer, delayMs, EventSlot::TrackTime | EventSlot::Repeat);
}
// !FUNC 0x0040aca0 END

// !FUNC 0x0040acc0 BEGIN
bool CAdvertising::CAdvertising_Dismiss() {
    PostEvent(CDSEventRecord::Command, CDSEventRecord::Cancel, 0, 0);
    return true;
}
// !FUNC 0x0040acc0 END

// !FUNC 0x0040b4b0 BEGIN
void CAdvertising::OnTimer(uint) {
    CAdvertising_Dismiss();
    Scheduler_SuspendSlot(DismissTimer);
}
// !FUNC 0x0040b4b0 END

// !FUNC 0x0040b4d0 BEGIN
void CAdvertising::OnMouseDown(const int* point, ushort buttons) {
    CDSView::OnMouseDown(point, buttons);
    if (!dismissBlocked)
        CAdvertising_Dismiss();
}
// !FUNC 0x0040b4d0 END

// !FUNC 0x0040b500 BEGIN
bool CAdvertising::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (CWindow::CDSView_OnKeyDown(key, systemKey))
        return true;
    if (dismissBlocked)
        return false;
    return CAdvertising_Dismiss();
}
// !FUNC 0x0040b500 END

// !FUNC 0x0040e5f0 BEGIN
CAdvertising::CAdvertising()
    : CWindow(ViewRect(0, 0, CBulanci::ScreenWidth, CBulanci::ScreenHeight), false) {
    CDSView_AddChild(new CBlackView(CDSRect(0, 0, CBulanci::ScreenWidth, CBulanci::ScreenHeight)), NULL);
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::MouseDown | CDSEventRecord::Command);
    dismissBlocked = false;
}
// !FUNC 0x0040e5f0 END

// !FUNC 0x0040e710 BEGIN
ClassRegEntry* CAdvertising::GetObjectClassTable() {
    return &registration;
}
// !FUNC 0x0040e710 END

// !FUNC 0x0040e720 BEGIN
// !FUNC 0x0040e720 END

// !FUNC 0x0040e730 BEGIN
// !FUNC 0x0040e730 END

// !FUNC 0x0040e740 BEGIN
// !FUNC 0x0040e740 END

// !FUNC 0x0040e750 BEGIN
// !FUNC 0x0040e750 END

// !FUNC 0x0040fb70 BEGIN
// !FUNC 0x0040fb70 END

// !FUNC 0x0040fe30 BEGIN
void CAdvertising::LoadSplashImage(uint imageId, uint delayMs) {
    CDSImage::RasterRef image(dsApp->resources->GetResource(imageId, NULL));
    const CDSImage::Point size = image->dimensions;
    CDSView_AddChild(new CDSBitmap((CBulanci::ScreenWidth - size.x) / 2,
                                   (CBulanci::ScreenHeight - size.y) / 2, image), NULL);
    ArmDismissTimer(delayMs);
}
// !FUNC 0x0040fe30 END

// !FUNC 0x00401a10 BEGIN
// !FUNC 0x00401a10 END

// !FUNC 0x0040f250 BEGIN
void* __cdecl CAdvertising::CreateObject() {
    return new CAdvertising;
}
// !FUNC 0x0040f250 END

// !FUNC 0x0047b9e0 BEGIN
ClassRegEntry CAdvertising::registration(CAdvertising::ClassId, &windowClass, CAdvertising::CreateObject);
// !FUNC 0x0047b9e0 END

// !FUNC 0x0047e190 BEGIN
// !FUNC 0x0047e190 END

// !FUNC 0x0047ba10 BEGIN
CDSInterfaceLink CAdvertising::updatedLink(&registration, &updatedInterface,
    CastClassInterface<CAdvertising, IDSUpdated>);
// !FUNC 0x0047ba10 END

// !FUNC 0x0047e1a0 BEGIN
// !FUNC 0x0047e1a0 END
