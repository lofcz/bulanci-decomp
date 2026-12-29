#include "CTeleportPoint.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bde0 BEGIN
ClassRegEntry teleportPointClass(0x811, &DAT_004b3768, CTeleportPoint::CreateObject);
// !FUNC 0x0047bde0 END

// !FUNC 0x0047e2e0 BEGIN
// VC8 generates the cleanup for teleportPointClass.
// !FUNC 0x0047e2e0 END

// !FUNC 0x0041a920 BEGIN
/* 41A920-41A965 00045 */
CTeleportPoint::CTeleportPoint() {}
// !FUNC 0x0041a920 END

// !FUNC 0x0041a970 BEGIN
/* 41A970-41A976 00006 */
char** CTeleportPoint::GetObjectClassTable() {
    return reinterpret_cast<char**>(&teleportPointClass);
}
// !FUNC 0x0041a970 END

// !FUNC 0x0041bd20 BEGIN
/* 41BD20-41BD87 00067 */
void* __cdecl CTeleportPoint::CreateObject() {
    return new CTeleportPoint;
}
// !FUNC 0x0041bd20 END

// !FUNC 0x0041c9a0 BEGIN
/* 41C9A0-41CB62 001C2 */
CTeleportPoint::CTeleportPoint(CBulanek*, CGaming*, bool) { STUB_BODY(); }
// !FUNC 0x0041c9a0 END

// !FUNC 0x0041fed0 BEGIN
/* 41FED0-41FF8E 000BE */
void CTeleportPoint::OnFrameTime(CDSImage::Raster*, uint time) {
    if (centerOnTarget) {
        if (ushort(time) != 0xffff || gaming->MissingFlags(Modal))
            return;
        target->FinishTeleport();
    } else if (ushort(time) == 0) {
        CDSRect destination(0, 0, 0, 0), actor(0, 0, 0, 0);
        GetWorldCollisionRect(&destination);
        target->GetWorldCollisionRect(&actor);
        int x = target->GetBounds().left - actor.left + destination.left;
        int y = target->GetBounds().top - actor.top + destination.top;
        active = 0;
        target->SetPosition(x, y);
        target->UpdateFacingAxisAfterTeleport();
    }
}
// !FUNC 0x0041fed0 END

