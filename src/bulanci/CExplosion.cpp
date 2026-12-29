#include "CExplosion.h"
#include "CDSClassRegistry.h"
#include "CGaming.h"
#include "CMina.h"

// !FUNC 0x0047be70 BEGIN
ClassRegEntry explosionClass(0x817, &DAT_004b3768,
    CExplosion::CreateObject);
// !FUNC 0x0047be70 END

// !FUNC 0x0047e310 BEGIN
// Compiler-generated cleanup for explosionClass.
// !FUNC 0x0047e310 END

// !FUNC 0x0041aad0 BEGIN
/* 41AAD0-41AB15 00045 */
CExplosion::CExplosion() {}
// !FUNC 0x0041aad0 END

// !FUNC 0x0041ab20 BEGIN
/* 41AB20-41AB26 00006 */
char** CExplosion::GetObjectClassTable() {
    return reinterpret_cast<char**>(&explosionClass);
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
void* CExplosion::CreateObject() {
    return new CExplosion;
}
// !FUNC 0x0041be00 END

// !FUNC 0x0041ce30 BEGIN
/* 41CE30-41CFA9 00179 */
CExplosion::CExplosion(const RECT*, uchar) { STUB_BODY(); }
// !FUNC 0x0041ce30 END

// !FUNC 0x0041e140 BEGIN
/* 41E140-41E2BC 0017C */
void CExplosion::ApplyAreaDamage() {
    struct Step { int x, y; };
    static const Step directions[] = {
        { -6, 0 }, { 6, 0 }, { 0, -6 }, { 0, 6 },
        { -4, -4 }, { 4, 4 }, { 4, -4 }, { -4, 4 }
    };
    RECT area = bounds;
    area.left -= 60;
    area.top -= 60;
    area.right += 60;
    area.bottom += 60;
    CGameView* entities[1024];
    CGaming* game = gaming;
    int count = game->CExplosion_CollectEntitiesInBlastRect(&area, entities, true);
    if (!count)
        return;

    int y = (area.bottom + area.top - 4) / 2;
    int x = (area.right + area.left - 4) / 2;
    CDSRect center(x, y, x + 4, y + 4);
    DamageAtPoint(center, entities, count, true, 0);
    int direction = 8;
    while (direction--) {
        CDSRect point = center;
        const int dx = directions[direction].x;
        const int dy = directions[direction].y;
        int distance = 15;
        while (distance--) {
            point.left += dx;
            point.top += dy;
            point.right += dx;
            point.bottom += dy;
            if (DamageAtPoint(point, entities, count, distance > 3, direction & 3))
                break;
        }
    }
    int mines = game->CExplosion_CollectLandminesInBlastRect(&area, entities);
    while (mines)
        static_cast<CMina*>(entities[--mines])->ExplodeMine();
}
// !FUNC 0x0041e140 END

// !FUNC 0x0041efe0 BEGIN
/* 41EFE0-41F00C 0002C */
void CExplosion::OnFrameTime(CDSImage::Raster*, uint time) {
    switch (static_cast<ushort>(time)) {
    case 0:
        ApplyAreaDamage();
        break;
    case 0xffff:
        PostDetach();
        break;
    }
}
// !FUNC 0x0041efe0 END

