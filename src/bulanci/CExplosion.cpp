#include "CExplosion.h"
#include "GameResource.h"
#include "CDSClassRegistry.h"
#include "CGaming.h"
#include "CMina.h"
#include "CDeath.h"
#include "CWeapon.h"
#include "GameEvent.h"
#include "CDSApp.h"
#include "IDSVideoSource.h"
#include "GameSound.h"

ClassRegEntry CExplosion::classInfo(ClassId, &CAnim::classInfo, CreateObject);

CExplosion::CExplosion() {}

ClassRegEntry* CExplosion::GetObjectClassTable() {
    return &classInfo;
}

bool CExplosion::DamageAtPoint(const CDSRect& probe, CGameView* entities[], int count, bool closeRange,
                               int hitFlags) {
    enum { MaxHitsPerProbe = 4 };
    CDSRect hitbox(0, 0, 0, 0);
    while (count--) {
        CGameView* entity = entities[count];
        if (!entity)
            continue;
        uchar slot = entity->GetSlot();
        if (slot == GameSlot::None)
            continue;
        entity->GetWorldCollisionRect(&hitbox);
        if (!CDSRect(probe).Intersect(hitbox).IsEmpty()) {
            CGaming* arena = gaming;
            CDSImage::Point coords;
            if (arena->TryGetPlayerCoords(slot, &coords)) {
                if (closeRange)
                    hitFlags |= CDeath::Blast;
                int hits = 0;
                while (entities[count]) {
                    arena->ResolvePlayerHit(slot, ownerSlot, static_cast<uchar>(hitFlags), &coords, true);
                    entities[count] = arena->FindEntity(slot);
                    if (++hits == MaxHitsPerProbe)
                        return true;
                }
                return false;
            }
            return true;
        }
    }
    return false;
}

void* CExplosion::CreateObject() {
    return new CExplosion;
}

CExplosion::CExplosion(const RECT* source, uchar owner) {
    EnableEvents(CDSEventRecord::Notify);
    ownerSlot = owner;
    CDSReference<IDSVideoSource> sequence(
        dsApp->resources->GetResource(GameResource::ExplosionSequence, NULL), IDSVideoSource::interfaceInfo);
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);

    bounds.Offset((source->right - source->left - bounds.right) / 2,
                  (source->bottom - source->top - bounds.bottom) / 2);
    bounds.OffsetByOrigin(*source);
    CDSAudioPlayer::PlayAndRelease(GameSound::TriggerBankSample(
        GameSound::EffectsChannel, GameSound::effectsBank, CWeapon::Explosion,
        GameSound::GetPan(&bounds)));
    SetDepthOffset(0);
}

void CExplosion::ApplyAreaDamage() {
    enum {
        BlastMargin = 60, ProbeSize = 4, CandidateCapacity = 1024,
        StepsPerRay = 15, OuterSteps = 4, AxialStep = 6, DiagonalStep = 4
    };
    struct Step {
        int x, y;
    };
    static const Step directions[] = {
        { -AxialStep, 0 }, { AxialStep, 0 }, { 0, -AxialStep }, { 0, AxialStep },
        { -DiagonalStep, -DiagonalStep }, { DiagonalStep, DiagonalStep },
        { DiagonalStep, -DiagonalStep }, { -DiagonalStep, DiagonalStep }
    };
    RECT area = bounds;
    area.right += BlastMargin;
    area.bottom += BlastMargin;
    area.left -= BlastMargin;
    area.top -= BlastMargin;
    CGameView* entities[CandidateCapacity];
    CGaming* game = gaming;
    int count = game->CollectEntitiesInRect(&area, entities, true);
    if (!count)
        return;

    CDSRect::Corner topLeft, bottomRight;
    topLeft.y = (area.top + area.bottom - ProbeSize) / 2;
    topLeft.x = (area.left + area.right - ProbeSize) / 2;
    bottomRight.y = topLeft.y + ProbeSize;
    bottomRight.x = topLeft.x + ProbeSize;
    CDSRect center(0, 0, 0, 0);
    center.SetCorner(bottomRight.x, bottomRight.y);
    center.SetOrigin(topLeft);
    DamageAtPoint(center, entities, count, true, GameDirection::Left);
    int ray = _countof(directions);
    while (ray--) {
        CDSRect probe = center;
        const int dx = directions[ray].x;
        const int dy = directions[ray].y;
        int remaining = StepsPerRay;
        while (remaining--) {
            probe.Offset(dx, dy);
            const bool closeRange = remaining > OuterSteps - 1;
            const int hitDirection = ray & GameDirection::Mask;
            if (DamageAtPoint(probe, entities, count, closeRange, hitDirection))
                break;
        }
    }
    int mines = game->CollectMinesInRect(&area, entities);
    while (mines)
        static_cast<CMina*>(entities[--mines])->ExplodeMine();
}

void CExplosion::OnFrameMarker(CDSImage::Raster*, ushort marker) {
    switch (marker) {
    case FirstMarker:
        ApplyAreaDamage();
        break;
    case ODSImage::EndOfTrack:
        PostDetach();
        break;
    }
}
