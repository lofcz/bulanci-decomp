#include "CExplosion.h"
#include "CDSClassRegistry.h"
#include "CGaming.h"
#include "CMina.h"
#include "CDeath.h"
#include "CWeapon.h"
#include "GameEvent.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "_Globals.h"

// !FUNC 0x0047be70 BEGIN
ClassRegEntry explosionClass(CExplosion::ClassId, &animClass, CExplosion::CreateObject);
// !FUNC 0x0047be70 END

// !FUNC 0x0047e310 BEGIN
// !FUNC 0x0047e310 END

// !FUNC 0x0041aad0 BEGIN
CExplosion::CExplosion() {}
// !FUNC 0x0041aad0 END

// !FUNC 0x0041ab20 BEGIN
ClassRegEntry* CExplosion::GetObjectClassTable() {
    return &explosionClass;
}
// !FUNC 0x0041ab20 END

// !FUNC 0x0041b250 BEGIN
bool CExplosion::DamageAtPoint(const CDSRect& area, CGameView* entities[], int count,
                               bool closeRange, int direction) {
    enum { MaxHits = 4 };
    CDSRect hitbox(0, 0, 0, 0);
    while (count--) {
        CGameView* entity = entities[count];
        if (!entity)
            continue;
        uchar slot = entity->GetSlot();
        if (slot == GameSlot::None)
            continue;
        entity->GetWorldCollisionRect(&hitbox);
        if (!CDSRect(area).Intersect(hitbox).IsEmpty()) {
            CGaming* arena = gaming;
            CDSImage::Point coords;
            if (arena->TryGetPlayerCoords(slot, &coords)) {
                if (closeRange)
                    direction |= CDeath::Blast;
                int hits = 0;
                while (entities[count]) {
                    arena->ResolvePlayerHit(slot, ownerSlot, static_cast<uchar>(direction), &coords, true);
                    entities[count] = arena->CGaming_GetObjectAtSlotSafe(slot);
                    if (++hits == MaxHits)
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
void* CExplosion::CreateObject() {
    return new CExplosion;
}
// !FUNC 0x0041be00 END

// !FUNC 0x0041ce30 BEGIN
CExplosion::CExplosion(const RECT* source, uchar owner) {
    enum { ExplosionSequence = 0x100b2 };
    EnableEvents(CDSEventRecord::Notify);
    ownerSlot = owner;
    CDSStreamReference<IDSVideoSource> sequence(
        dsApp->resources->GetResource(ExplosionSequence, NULL), videoSourceInterface);
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);

    bounds.Offset((source->right - source->left - bounds.right) / 2,
                  (source->bottom - source->top - bounds.bottom) / 2);
    bounds.OffsetByOrigin(*source);
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, effectsBank, CWeapon::Explosion,
            _Globals::ComputeSpatialPan(&bounds), NULL, true), false);
    SetDepthOffset(0);
}
// !FUNC 0x0041ce30 END

// !FUNC 0x0041e140 BEGIN
void CExplosion::ApplyAreaDamage() {
    enum { BlastMargin = 60, ProbeSize = 4, Steps = 15, LastOuterStep = 3 };
    struct Step { int x, y; };
    static const Step directions[] = {
        { -6, 0 }, { 6, 0 }, { 0, -6 }, { 0, 6 },
        { -4, -4 }, { 4, 4 }, { 4, -4 }, { -4, 4 }
    };
    RECT area = bounds;
    area.right += BlastMargin;
    area.bottom += BlastMargin;
    area.left -= BlastMargin;
    area.top -= BlastMargin;
    CGameView* entities[1024];
    CGaming* game = gaming;
    int count = game->CExplosion_CollectEntitiesInBlastRect(&area, entities, true);
    if (!count)
        return;

    CDSRect::Corner topLeft, bottomRight;
    topLeft.y = (area.top + area.bottom - ProbeSize) / 2;
    topLeft.x = (area.left + area.right - ProbeSize) / 2;
    bottomRight.y = topLeft.y + ProbeSize;
    bottomRight.x = topLeft.x + ProbeSize;
    CDSRect center(0, 0, 0, 0);
    center.BottomRight().Set(bottomRight);
    center.TopLeft().Set(topLeft);
    DamageAtPoint(center, entities, count, true, GameDirection::Left);
    int direction = sizeof(directions) / sizeof(directions[0]);
    while (direction--) {
        CDSRect point = center;
        const int dx = directions[direction].x;
        const int dy = directions[direction].y;
        int remaining = Steps;
        while (remaining--) {
            point.Offset(dx, dy);
            if (DamageAtPoint(point, entities, count, remaining > LastOuterStep, direction & CDeath::DirectionMask))
                break;
        }
    }
    int mines = game->CExplosion_CollectLandminesInBlastRect(&area, entities);
    while (mines)
        static_cast<CMina*>(entities[--mines])->ExplodeMine();
}
// !FUNC 0x0041e140 END

// !FUNC 0x0041efe0 BEGIN
void CExplosion::OnFrameTime(CDSImage::Raster*, ushort time) {
    switch (time) {
    case 0:
        ApplyAreaDamage();
        break;
    case ODSImage::EndOfTrack:
        PostDetach();
        break;
    }
}
// !FUNC 0x0041efe0 END
