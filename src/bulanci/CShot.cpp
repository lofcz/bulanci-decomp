#include "CShot.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CExplosion.h"

// !FUNC 0x0047bc90 BEGIN
/* 47BC90-47BCB5 00025 */
ClassRegEntry shotClass(0x7f2, &DAT_004b3804, CShot::CreateObject);
// !FUNC 0x0047bc90 END

// !FUNC 0x0047e270 BEGIN
/* 47E270-47E271 00001 */
// Compiler-generated exit callback for shotClass.
// !FUNC 0x0047e270 END

// !FUNC 0x0047bcc0 BEGIN
/* 47BCC0-47BCE5 00025 */
CDSInterfaceLink shotUpdated(&shotClass, &DAT_004b7c40,
    CastClassInterface<CShot, IDSUpdated>);
// !FUNC 0x0047bcc0 END

// !FUNC 0x0047e280 BEGIN
/* 47E280-47E281 00001 */
// Compiler-generated exit callback for shotUpdated.
// !FUNC 0x0047e280 END

// !FUNC 0x004170e0 BEGIN
/* 4170E0-4170E6 00006 */
ClassRegEntry* CShot::GetObjectClassTable() {
    return &shotClass;
}
// !FUNC 0x004170e0 END

// !FUNC 0x00417b30 BEGIN
/* 417B30-417BC6 00096 */
void CShot::CShot_ComputePelletRect(RECT* base, RECT* pellet, int index) {
    if (facing != 0 && facing != 1) {
        int width = sprite->dimensions.x;
        pellet->left = base->left + (base->right - base->left - width) * index / 4;
        pellet->right = pellet->left + width;
        pellet->top = base->top;
        pellet->bottom = base->bottom;
    } else {
        int height = sprite->dimensions.y;
        pellet->top = base->top + (base->bottom - base->top - height) * index / 4;
        pellet->bottom = pellet->top + height;
        pellet->left = base->left;
        pellet->right = base->right;
    }
}
// !FUNC 0x00417b30 END

// !FUNC 0x00417bd0 BEGIN
/* 417BD0-417C71 000A1 */
void CShot::Render() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* target = app->GetBackBuffer();
    if (shotType != 0 && shotType != 2) {
        RECT pellet = { 0, 0, 0, 0 };
        for (int index = 0, bit = 1; index < 5; ++index, bit <<= 1) {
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
/* 418F70-418FD7 00067 */
void* __cdecl CShot::CreateObject() {
    return new CShot;
}
// !FUNC 0x00418f70 END

// !FUNC 0x00419b40 BEGIN
/* 419B40-419C98 00158 */
void CShot::OnTimer(uint) {
    CDSRect next = bounds;
    switch (facing) {
    case 0:
        next.left -= 40;
        next.right -= 40;
        if (shotType == 1) {
            next.top -= 5;
            next.bottom += 5;
            SetDepthOffset(depthOffset - 5);
        } else {
            next.top -= spread;
            next.bottom -= spread;
        }
        break;
    case 1:
        next.left += 40;
        next.right += 40;
        if (shotType == 1) {
            next.top -= 5;
            next.bottom += 5;
            SetDepthOffset(depthOffset - 5);
        } else {
            next.top += spread;
            next.bottom += spread;
        }
        break;
    case 2:
        next.top -= 40;
        next.bottom -= 40;
        if (shotType == 1) {
            next.left -= 5;
            next.right += 5;
        } else {
            next.left -= spread;
            next.right -= spread;
        }
        break;
    case 3:
        next.top += 40;
        next.bottom += 40;
        if (shotType == 1) {
            next.left -= 5;
            next.right += 5;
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
/* 41B1D0-41B203 00033 */
void CShot::QueuePlayback(void* queue) {
    if (!(Scheduler_GetEventSlot(0)->flags & IDSUpdated::EventSlot::Suspended)) {
        PauseEntry::Append(static_cast<CDynPtrArray*>(queue), PauseEntry::Timer, Scheduler_GetEventSlot(0));
    }
}
// !FUNC 0x0041b1d0 END

// !FUNC 0x0041de60 BEGIN
/* 41DE60-41DF60 00100 */
uchar CShot::TraceCollision(RECT* destination, CDSRect* previous, uchar* result) {
    CDSRect overlap;
    for (int step = 0; step < 4; ++step) {
        int dx = (destination->left - previous->left) * (step + 1) / 4;
        int dy = (destination->top - previous->top) * (step + 1) / 4;
        CDSRect bounds(previous->left, previous->top, previous->right, previous->bottom);
        bounds.left += dx;
        bounds.top += dy;
        bounds.right += dx;
        bounds.bottom += dy;
        bounds.Union(*previous);
        CGaming* world = gaming;
        CGameView* hit = world->SpatialQuery(bounds, *previous, &overlap, true, true);
        *result = 255;
        if (hit) {
            ResolveHit(hit, gaming);
            return 1;
        }
    }
    if (destination->left < 0 || destination->top < 0 ||
            destination->right > 799 || destination->bottom > 515)
        return 1;
    return 0;
}
// !FUNC 0x0041de60 END

// !FUNC 0x0041df60 BEGIN
/* 41DF60-41E065 00105 */
void CShot::CDSView_SetRect(CDSRect* destination) {
    CDSRect previousBounds = bounds;
    CGameView::CDSView_SetRect(destination);
    uchar result;
    if (shotType != 0 && shotType < 2) {
        CDSRect oldPellet(0, 0, 0, 0);
        CDSRect newPellet(0, 0, 0, 0);
        for (int index = 0, bit = 1; index < 5; ++index, bit <<= 1) {
            if (activePellets & bit) {
                CShot_ComputePelletRect(&previousBounds, &oldPellet, index);
                CShot_ComputePelletRect(destination, &newPellet, index);
                if (TraceCollision(&newPellet, &oldPellet, &result))
                    activePellets &= ~bit;
            }
        }
        if (!activePellets)
            expired = true;
    } else if (TraceCollision(destination, &previousBounds, &result)) {
        expired = true;
    }
}
// !FUNC 0x0041df60 END

// !FUNC 0x0041dd70 BEGIN
/* 41DD70-41DE5C 000EC */
void CShot::ResolveHit(CGameView* target, CGaming* world) {
    uchar player = target->slot;
    if (shotType == 2) {
        target->gaming->CGaming_AddEntity(new CExplosion(&bounds, shooter), true);
    } else {
        CDSImage::Point coords;
        if (world->TryGetPlayerCoords(player, &coords))
            world->ResolvePlayerHit(player, shooter, facing, &coords, true);
    }
}
// !FUNC 0x0041dd70 END
