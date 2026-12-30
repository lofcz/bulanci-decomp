#include "CShot.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CExplosion.h"

DS_IMPLEMENT_CLASS(CShot, CGameView);
DS_IMPLEMENT_INTERFACE(CShot, IDSUpdated, updatedLink);

void CShot::ComputePelletRect(RECT* base, RECT* pellet, int index) {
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
                ComputePelletRect(&bounds, &pellet, index);
                target->BlitDispatch(&pellet, sprite, NULL, NULL);
            }
        }
    } else {
        target->BlitDispatch(&screenBounds, sprite, NULL, NULL);
    }
}

void CShot::OnTimer(uint) {
    CDSRect next = bounds;
    switch (facing) {
    case GameDirection::Left:
        next.left -= TravelStep;
        next.right -= TravelStep;
        if (shotType == Buckshot) {
            next.top -= BuckshotSpreadStep;
            next.bottom += BuckshotSpreadStep;
            SetDepthOffset(depthOffset - BuckshotSpreadStep);
        } else {
            next.top -= burstDrift;
            next.bottom -= burstDrift;
        }
        break;
    case GameDirection::Right:
        next.left += TravelStep;
        next.right += TravelStep;
        if (shotType == Buckshot) {
            next.top -= BuckshotSpreadStep;
            next.bottom += BuckshotSpreadStep;
            SetDepthOffset(depthOffset - BuckshotSpreadStep);
        } else {
            next.top += burstDrift;
            next.bottom += burstDrift;
        }
        break;
    case GameDirection::Up:
        next.top -= TravelStep;
        next.bottom -= TravelStep;
        if (shotType == Buckshot) {
            next.left -= BuckshotSpreadStep;
            next.right += BuckshotSpreadStep;
        } else {
            next.left -= burstDrift;
            next.right -= burstDrift;
        }
        break;
    case GameDirection::Down:
        next.top += TravelStep;
        next.bottom += TravelStep;
        if (shotType == Buckshot) {
            next.left -= BuckshotSpreadStep;
            next.right += BuckshotSpreadStep;
        } else {
            next.left += burstDrift;
            next.right += burstDrift;
        }
        break;
    }
    AdaptDisplayRect(&next);
    if (expired) {
        SuspendSlot(FlightTimer);
        Hide();
    }
}

void CShot::QueuePlayback(CDynPtrArray* entries) {
    if (!GetEventSlot(FlightTimer)->IsSuspended())
        PauseEntry::Append(entries, GetEventSlot(FlightTimer));
}

bool CShot::TraceCollision(RECT* destination, CDSRect* previous, uchar* hitSlot) {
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
            return true;
        }
    }
    if (destination->left < 0 || destination->top < 0 || destination->right > GameArea::Right ||
        destination->bottom > GameArea::Bottom)
        return true;
    return false;
}

void CShot::SetBounds(CDSRect* destination) {
    CDSRect previousBounds = bounds;
    CGameView::SetBounds(destination);
    uchar hitSlot;
    if (shotType != Bullet && shotType < Rocket) {
        CDSRect oldPellet(0, 0, 0, 0);
        CDSRect newPellet(0, 0, 0, 0);
        for (int index = 0, bit = 1; index < PelletCount; ++index, bit <<= 1) {
            if (activePellets & bit) {
                ComputePelletRect(&previousBounds, &oldPellet, index);
                ComputePelletRect(destination, &newPellet, index);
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
    uchar victim = target->GetSlot();
    if (shotType == Rocket) {
        target->GetGaming()->AddEntity(new CExplosion(&bounds, shooter), GameLayer::ByDepth);
    } else {
        CDSImage::Point position;
        if (world->PrepareLocalHit(victim, &position))
            world->ResolvePlayerHit(victim, shooter, facing, &position, true);
    }
}
