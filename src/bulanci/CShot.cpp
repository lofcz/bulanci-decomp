#include "CShot.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CExplosion.h"

// !FUNC 0x0047bc90 BEGIN
ClassRegEntry shotClass(CShot::ClassId, &DAT_004b3804, CShot::CreateObject);
// !FUNC 0x0047bc90 END

// !FUNC 0x0047e270 BEGIN
// !FUNC 0x0047e270 END

// !FUNC 0x0047bcc0 BEGIN
CDSInterfaceLink shotUpdated(&shotClass, &DAT_004b7c40,
    CastClassInterface<CShot, IDSUpdated>);
// !FUNC 0x0047bcc0 END

// !FUNC 0x0047e280 BEGIN
// !FUNC 0x0047e280 END

// !FUNC 0x004170e0 BEGIN
ClassRegEntry* CShot::GetObjectClassTable() {
    return &shotClass;
}
// !FUNC 0x004170e0 END

// !FUNC 0x00417b30 BEGIN
void CShot::CShot_ComputePelletRect(RECT* base, RECT* pellet, int index) {
    if (facing != GameDirection::Left && facing != GameDirection::Right) {
        int width = sprite->dimensions.x;
        pellet->left = base->left + (base->right - base->left - width) * index / (PelletCount - 1);
        pellet->right = pellet->left + width;
        pellet->top = base->top;
        pellet->bottom = base->bottom;
    } else {
        int height = sprite->dimensions.y;
        pellet->top = base->top + (base->bottom - base->top - height) * index / (PelletCount - 1);
        pellet->bottom = pellet->top + height;
        pellet->left = base->left;
        pellet->right = base->right;
    }
}
// !FUNC 0x00417b30 END

// !FUNC 0x00417bd0 BEGIN
void CShot::Render() {
    CDSImage::Raster* target = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    if (shotType != Bullet && shotType != Rocket) {
        RECT pellet = { 0, 0, 0, 0 };
        for (int index = 0, bit = 1; index < PelletCount; ++index, bit <<= 1) {
            if (activePellets & bit) {
                CShot_ComputePelletRect(&bounds, &pellet, index);
                target->BlitDispatch(&pellet, sprite, 0, 0);
            }
        }
    } else {
        target->BlitDispatch(&screenBounds, sprite, 0, 0);
    }
}
// !FUNC 0x00417bd0 END

// !FUNC 0x00418f70 BEGIN
void* __cdecl CShot::CreateObject() {
    return new CShot;
}
// !FUNC 0x00418f70 END

// !FUNC 0x00419b40 BEGIN
void CShot::OnTimer(uint) {
    CDSRect next = bounds;
    switch (facing) {
    case GameDirection::Left:
        next.left -= TravelStep;
        next.right -= TravelStep;
        if (shotType == Buckshot) {
            next.top -= SpreadStep;
            next.bottom += SpreadStep;
            SetDepthOffset(depthOffset - SpreadStep);
        } else {
            next.top -= spread;
            next.bottom -= spread;
        }
        break;
    case GameDirection::Right:
        next.left += TravelStep;
        next.right += TravelStep;
        if (shotType == Buckshot) {
            next.top -= SpreadStep;
            next.bottom += SpreadStep;
            SetDepthOffset(depthOffset - SpreadStep);
        } else {
            next.top += spread;
            next.bottom += spread;
        }
        break;
    case GameDirection::Up:
        next.top -= TravelStep;
        next.bottom -= TravelStep;
        if (shotType == Buckshot) {
            next.left -= SpreadStep;
            next.right += SpreadStep;
        } else {
            next.left -= spread;
            next.right -= spread;
        }
        break;
    case GameDirection::Down:
        next.top += TravelStep;
        next.bottom += TravelStep;
        if (shotType == Buckshot) {
            next.left -= SpreadStep;
            next.right += SpreadStep;
        } else {
            next.left += spread;
            next.right += spread;
        }
        break;
    }
    AdaptDisplayRect(&next);
    if (expired) {
        Scheduler_SuspendSlot(0);
        Hide();
    }
}
// !FUNC 0x00419b40 END

// !FUNC 0x0041b1d0 BEGIN
void CShot::QueuePlayback(void* queue) {
    if (!(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
        PauseEntry::Append(static_cast<CDynPtrArray*>(queue), PauseEntry::Timer, Scheduler_GetEventSlot(0));
}
// !FUNC 0x0041b1d0 END

// !FUNC 0x0041de60 BEGIN
uchar CShot::TraceCollision(RECT* destination, CDSRect* previous, uchar* hitSlot) {
    CDSRect overlap;
    for (int step = 0; step < TraceSteps; ++step) {
        int dx = (destination->left - previous->left) * (step + 1) / TraceSteps;
        int dy = (destination->top - previous->top) * (step + 1) / TraceSteps;
        CDSRect swept(previous->left, previous->top, previous->right, previous->bottom);
        swept.Offset(dx, dy);
        swept.Union(*previous);
        CGaming* world = gaming;
        CGameView* hit = world->SpatialQuery(swept, *previous, &overlap, true, true);
        *hitSlot = GameSlot::None;
        if (hit) {
            ResolveHit(hit, gaming);
            return 1;
        }
    }
    if (destination->left < 0 || destination->top < 0 ||
            destination->right > GameArea::Right || destination->bottom > GameArea::Bottom)
        return 1;
    return 0;
}
// !FUNC 0x0041de60 END

// !FUNC 0x0041df60 BEGIN
void CShot::CDSView_SetRect(CDSRect* destination) {
    CDSRect previousBounds = bounds;
    CGameView::CDSView_SetRect(destination);
    uchar hitSlot;
    if (shotType != Bullet && shotType < Rocket) {
        CDSRect oldPellet(0, 0, 0, 0);
        CDSRect newPellet(0, 0, 0, 0);
        for (int index = 0, bit = 1; index < PelletCount; ++index, bit <<= 1) {
            if (activePellets & bit) {
                CShot_ComputePelletRect(&previousBounds, &oldPellet, index);
                CShot_ComputePelletRect(destination, &newPellet, index);
                if (TraceCollision(&newPellet, &oldPellet, &hitSlot))
                    activePellets &= ~bit;
            }
        }
        if (!activePellets)
            expired = true;
    } else if (TraceCollision(destination, &previousBounds, &hitSlot)) {
        expired = true;
    }
}
// !FUNC 0x0041df60 END

// !FUNC 0x0041dd70 BEGIN
void CShot::ResolveHit(CGameView* target, CGaming* world) {
    uchar player = target->GetSlot();
    if (shotType == Rocket) {
        target->GetGaming()->CGaming_AddEntity(new CExplosion(&bounds, shooter), GameLayer::ByDepth);
    } else {
        CDSImage::Point coords;
        if (world->TryGetPlayerCoords(player, &coords))
            world->ResolvePlayerHit(player, shooter, facing, &coords, true);
    }
}
// !FUNC 0x0041dd70 END
