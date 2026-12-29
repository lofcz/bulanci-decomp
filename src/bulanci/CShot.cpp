#include "CShot.h"
#include "_Globals.h"
#include "CDSApp.h"
#include "CGaming.h"
#include "CExplosion.h"

// !FUNC 0x004170e0 BEGIN
/* 4170E0-4170E6 00006 */
uchar* CShot::CShot_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b37bc);
}
// !FUNC 0x004170e0 END

// !FUNC 0x004170f0 BEGIN
/* 4170F0-41714D 0005D */
// Virtual destructor generated from CGameView and IDSUpdated.
// !FUNC 0x004170f0 END

// !FUNC 0x00417150 BEGIN
/* 417150-417158 00008 */
uchar CShot::CShot_DtorScalar_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00417150 END

// !FUNC 0x00417160 BEGIN
/* 417160-417168 00008 */
uchar CShot::CShot_DtorScalar_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00417160 END

// !FUNC 0x00417170 BEGIN
/* 417170-41717B 0000B */
uchar CShot::CShot_DtorScalar_thunk_Sub88(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00417170 END

// !FUNC 0x00417180 BEGIN
/* 417180-417188 00008 */
uchar CShot::CShot_DtorScalar_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00417180 END

// !FUNC 0x00417190 BEGIN
/* 417190-4171AE 0001E */
// Q14: Explicit scalar deleting destructor.
void* CShot::CShot_DtorScalar(uint flags) {
    this->CShot::~CShot();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x00417190 END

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
void CShot::CShot_Draw() {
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

// !FUNC 0x00418ed0 BEGIN
/* 418ED0-418EDB 0000B */
uchar CShot::CShot_ReleaseViaVtable_thunk_Sub88(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418ed0 END

// !FUNC 0x00418f70 BEGIN
/* 418F70-418FD7 00067 */
void* __cdecl CShot::CreateObject() {
    return new CShot;
}
// !FUNC 0x00418f70 END

// !FUNC 0x00419b40 BEGIN
/* 419B40-419C98 00158 */
void CShot::OnTimer(uint) {
    RECT next = bounds;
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

// !FUNC 0x0041a980 BEGIN
/* 41A980-41A98B 0000B */
uchar CShot::CDSChain_AdjustThisOffset_ThisMinus84(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041a980 END

// !FUNC 0x0041b1d0 BEGIN
/* 41B1D0-41B203 00033 */
void CShot::CShot_SchedulerTick(void* queue) {
    if (!(Scheduler_GetEventSlot(0)->flags & IDSUpdated::EventSlot::Suspended)) {
        _Globals::Scheduler_EnqueueEvent(queue, 1, reinterpret_cast<uint>(Scheduler_GetEventSlot(0)));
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
void CShot::CShot_Update(RECT* destination) {
    CDSRect previousBounds = bounds;
    CGameView_Update(reinterpret_cast<int*>(destination));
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

// !FUNC 0x0041edf0 BEGIN
/* 41EDF0-41EFAB 001BB */
uchar CShot::CShot_Ctor(int* param_1, CGameView* param_2, uchar param_3, uchar param_4, uchar param_5, int param_6) { STUB_BODY(); return 0; }
// !FUNC 0x0041edf0 END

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
