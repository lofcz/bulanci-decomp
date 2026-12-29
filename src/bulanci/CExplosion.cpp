#include "CExplosion.h"
#include "CGaming.h"

// !FUNC 0x0041aad0 BEGIN
/* 41AAD0-41AB15 00045 */
CExplosion::CExplosion() {}
// !FUNC 0x0041aad0 END

// !FUNC 0x0041ab20 BEGIN
/* 41AB20-41AB26 00006 */
char** CExplosion::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b386c);
}
// !FUNC 0x0041ab20 END

// !FUNC 0x0041b250 BEGIN
/* 41B250-41B383 00133 */
bool CExplosion::DamageAtPoint(const CDSRect& area, CGameView* entities[], int count, bool closeRange, int direction) {
    CDSRect collision(0, 0, 0, 0);
    while (count--) {
        CGameView* entity = entities[count];
        if (!entity)
            continue;
        uchar slot = entity->GetSlot();
        if (slot == 0xff)
            continue;
        entity->GetWorldCollisionRect(&collision);
        if (!CDSRect(area).Intersect(collision).IsEmpty()) {
            CGaming* game = gaming;
            CDSImage::Point coords;
            if (game->TryGetPlayerCoords(slot, &coords)) {
                if (closeRange)
                    direction |= 0x80;
                int hits = 0;
                while (entities[count]) {
                    game->ResolvePlayerHit(slot, ownerSlot, static_cast<uchar>(direction), &coords, true);
                    entities[count] = game->CGaming_GetObjectAtSlotSafe(slot);
                    if (++hits == 4)
                        return true;
                }
                return false;
            }
            return true;
        }
    }
    return false;
}
// !FUNC 0x0041b250 END

// !FUNC 0x0041be00 BEGIN
/* 41BE00-41BE67 00067 */
CExplosion* CExplosion::CreateObject() {
    return new CExplosion;
}
// !FUNC 0x0041be00 END

// !FUNC 0x0041ce30 BEGIN
/* 41CE30-41CFA9 00179 */
CExplosion::CExplosion(const RECT*, uchar) { STUB_BODY(); }
// !FUNC 0x0041ce30 END

// !FUNC 0x0041e140 BEGIN
/* 41E140-41E2BC 0017C */
void CExplosion::CExplosion_ApplyAreaDamage() { STUB_BODY(); }
// !FUNC 0x0041e140 END

// !FUNC 0x0041efe0 BEGIN
/* 41EFE0-41F00C 0002C */
uchar CExplosion::CExplosion_OnEvent(uint param_1, short param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0041efe0 END

