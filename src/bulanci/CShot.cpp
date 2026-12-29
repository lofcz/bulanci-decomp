#include "CShot.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CExplosion.h"

ClassRegEntry shotClass(CShot::ClassId, &gameViewClass, CShot::CreateObject);

CDSInterfaceLink shotUpdated(&shotClass, &updatedInterface,
    CastClassInterface<CShot, IDSUpdated>);

ClassRegEntry* CShot::GetObjectClassTable() {
    return &shotClass;
}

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

void CShot::Render() {
    CDSImage::Raster* target = dsApp->GetBackBuffer();
    if (shotType != Bullet && shotType != Rocket) {
        RECT pellet = { 0, 0, 0, 0 };
        for (int index = 0, bit = 1; index < PelletCount; ++index, bit <<= 1) {
            if (activePellets & bit) {
                CShot_ComputePelletRect(&bounds, &pellet, index);
                target->BlitDispatch(&pellet, sprite, NULL, NULL);
            }
        }
    } else {
        target->BlitDispatch(&screenBounds, sprite, NULL, NULL);
    }
}

void* __cdecl CShot::CreateObject() {
    return new CShot;
}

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
        Scheduler_SuspendSlot(FlightTimer);
        Hide();
    }
}

void CShot::QueuePlayback(void* queue) {
    if (!Scheduler_GetEventSlot(FlightTimer)->IsSuspended())
        PauseEntry::Append(static_cast<CDynPtrArray*>(queue), PauseEntry::Timer, Scheduler_GetEventSlot(FlightTimer));
}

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
    return destination->left < 0 || destination->top < 0 ||
           destination->right > GameArea::Right || destination->bottom > GameArea::Bottom;
}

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
