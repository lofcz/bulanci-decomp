// Test adapter for actor_replay.py. Record calls from the candidate without
// firing a second shot or changing the arena. Only rendering writes pixels.
#include "CBulanek.h"
#include "CWeapon.h"
#include "CShot.h"
#include "CDSApp.h"

CDSApp* dsApp;

namespace {
    enum Event { BoundsChanged = 1, Tick, UpdateArea, Ammo, WeaponSound, AnimationPlayed, Decrement, Shot, Insert };
    uint* words;
    uint count;
    uchar* imageBase;

    template<class Method>
    Method Original(uint address) {
        return reinterpret_cast<Method>(imageBase + (address - 0x400000));
    }

    void Emit(uint value) {
        if (count < 64)
            words[count++] = value;
    }

    void EmitRect(const RECT& bounds) {
        Emit(bounds.left);
        Emit(bounds.top);
        Emit(bounds.right);
        Emit(bounds.bottom);
    }
}

void CDSView::SetBounds(CDSRect* bounds) {
    Emit(BoundsChanged);
    EmitRect(*bounds);
}

void CGaming::TickPlayerCollisions(CBulanek*) {
    Emit(Tick);
}

void CGaming::UpdateTraceAreas(DangerZoneNode* area) {
    Emit(UpdateArea);
    Emit(area->id);
    EmitRect(area->bounds);
}

// These queries read current arena and timer state without advancing it.
CGameView* CGaming::FindEntity(uchar slot) {
    typedef CGameView* (__thiscall *Read)(CGaming*, uchar);
    return Original<Read>(0x416810)(this, slot);
}

int CGaming::CollectEntitiesInRect(const RECT* area, CGameView** hits, bool excludeFireThrough) {
    typedef int (__thiscall *Query)(CGaming*, const RECT*, CGameView**, bool);
    int found = Original<Query>(0x4183d0)(this, area, hits, excludeFireThrough);
    EmitRect(*area);
    Emit(found);
    return found;
}

extern "C" __declspec(dllexport) uint __cdecl TraceSlot(
        uchar* base, CBulanek* actor, uint target, int direction, bool useMask, uint* trace) {
    imageBase = base;
    words = trace;
    count = 0;
    bool clear = useMask ? actor->CheckSlotMaskCollisions(target, direction)
                         : actor->CheckSlotCollision(static_cast<uchar>(target), direction);
    Emit(clear);
    return count;
}

IDSUpdated::EventSlot* IDSUpdated::GetEventSlot(uint index) {
    typedef EventSlot* (__thiscall *Read)(IDSUpdated*, uint);
    return Original<Read>(0x42f1e0)(this, index);
}

bool IDSEventHandler::PostEvent(CDSEventRecord::Category, ushort, uint, uint) {
    // The test only runs movement on local player slots. A special-slot
    // notification here would be an unexpected side effect.
    Emit(0);
    return false;
}

extern "C" __declspec(dllexport) uint __cdecl TraceMovement(uchar* base, CBulanek* actor, uint* trace) {
    imageBase = base;
    words = trace;
    count = 0;
    actor->StepMovementAndCollision();
    return count;
}

extern "C" __declspec(dllexport) void __cdecl UnionRectangles(CDSRect* bounds, const CDSRect* other) {
    bounds->Union(*other);
}

uchar CBulanek::GetCurrentWeaponAmmo() const {
    typedef uchar (__thiscall *Read)(const CBulanek*);
    uchar result = Original<Read>(0x4173f0)(this);
    Emit(Ammo);
    Emit(result);
    return result;
}

void CWeapon::PlaySound(Sound id) {
    Emit(WeaponSound);
    Emit(id);
}

void CDSVideoPlayer::Play(bool repeat) {
    Emit(AnimationPlayed);
    Emit(repeat);
}

void CBulanek::DecrementWeaponAmmo() {
    Emit(Decrement);
}

// The test DLL resolves the external CShot constructor to this recorder.
// The real game constructs and draws the shot once, on its own turn.
class RecordedShot {
public:
    RecordedShot(const POINT& origin, CGaming* arena, uchar direction,
                 uchar owner, CShot::Type kind, const CDSCollection* frames);
};

RecordedShot::RecordedShot(const POINT& origin, CGaming* arena, uchar direction,
                           uchar owner, CShot::Type kind, const CDSCollection* frames) {
    Emit(Shot);
    Emit(origin.x);
    Emit(origin.y);
    Emit(reinterpret_cast<uint>(arena));
    Emit(direction);
    Emit(owner);
    Emit(kind);
    Emit(reinterpret_cast<uint>(frames));
}

void CGaming::AddEntity(CGameView* entity, GameLayer::Type layer) {
    Emit(Insert);
    Emit(layer);
    ::operator delete(entity);
}

void IDSImage::BlitDispatch(const RECT* dest, IDSImage* source, const RECT* area, const IDSImage::BlitOptions* options) {
    typedef void (__thiscall *Blit)(IDSImage*, const RECT*, IDSImage*, const RECT*, const IDSImage::BlitOptions*);
    Original<Blit>(0x4368d0)(this, dest, source, area, options);
}

extern "C" __declspec(dllexport) uint __cdecl TraceShot(
        uchar* base, CWeapon* weapon, int kind, uint* trace) {
    imageBase = base;
    words = trace;
    count = 0;
    if (kind)
        weapon->FireShotgun();
    else
        weapon->FirePistol();
    return count;
}

extern "C" __declspec(dllexport) uint __cdecl TraceActor(
        CBulanek* actor, CDSRect* bounds, uint* trace) {
    words = trace;
    count = 0;
    actor->CBulanek::SetBounds(bounds);
    return count;
}

extern "C" __declspec(dllexport) void __cdecl RenderShot(
        uchar* base, CDSApp* app, CShot* shot) {
    imageBase = base;
    dsApp = app;
    shot->CShot::Render();
}

// A later dirty rectangle may repaint or obscure a projectile. Count the
// changed pixels that actually survived through the cursor draw.
extern "C" __declspec(dllexport) uint __cdecl VisiblePixels(
        const ushort* before, const ushort* after, const ushort* frame, uint pixels) {
    uint visible = 0;
    for (uint i = 0; i < pixels; ++i) {
        if (before[i] != after[i] && frame[i] == after[i])
            ++visible;
    }
    return visible;
}
