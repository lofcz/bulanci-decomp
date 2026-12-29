#include "CExplosion.h"
#include "CDSClassRegistry.h"
#include "CGaming.h"
#include "CMina.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "_Globals.h"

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
ClassRegEntry* CExplosion::GetObjectClassTable() {
    return &explosionClass;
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

namespace {
    inline void Offset(RECT& rect, const long& x, const long& y) {
        rect.left += x;
        rect.top += y;
        rect.right += x;
        rect.bottom += y;
    }
}

// !FUNC 0x0041ce30 BEGIN
/* 41CE30-41CFA9 00179 */
CExplosion::CExplosion(const RECT* source, uchar owner) {
    EnableEvents(0x200);
    ownerSlot = owner;
    CDSStreamReference<IDSVideoSource> sequence(
        static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(0x100b2, 0), DAT_004b836c);
    BindSequence(sequence);
    SetTrack(0, 1, 0);

    bounds.Offset((source->right - source->left - bounds.right) / 2,
                  (source->bottom - source->top - bounds.bottom) / 2);
    Offset(bounds, source->left, source->top);
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(1, effectsBank, 1, _Globals::ComputeSpatialPan(&bounds), 0, true), false);
    SetDepthOffset(0);
}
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
    area.right += 60;
    area.bottom += 60;
    area.left -= 60;
    area.top -= 60;
    CGameView* entities[1024];
    CGaming* game = gaming;
    int count = game->CExplosion_CollectEntitiesInBlastRect(&area, entities, true);
    if (!count)
        return;

    CDSRect::Corner topLeft, bottomRight;
    topLeft.y = (area.top + area.bottom - 4) / 2;
    topLeft.x = (area.left + area.right - 4) / 2;
    bottomRight.y = topLeft.y + 4;
    bottomRight.x = topLeft.x + 4;
    CDSRect center(0, 0, 0, 0);
    center.BottomRight().Set(bottomRight);
    center.TopLeft().Set(topLeft);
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
void CExplosion::OnFrameTime(CDSImage::Raster*, ushort time) {
    switch (time) {
    case 0:
        ApplyAreaDamage();
        break;
    case 0xffff:
        PostDetach();
        break;
    }
}
// !FUNC 0x0041efe0 END

