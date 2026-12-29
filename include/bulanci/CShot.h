#ifndef BULANCI_CSHOT_H
#define BULANCI_CSHOT_H

#include "CGameView.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "CGaming.h"
#include "GameEvent.h"

class CShot : public CGameView, public IDSUpdated {
    enum { FlightTimer = 0, TravelStep = 40, SpreadStep = 5, TraceSteps = 4 };
    CDSImage::Raster* sprite;
    uchar facing;
    uchar shooter;
    uchar shotType;
    uchar activePellets;
    bool expired;
    int spread;

public:
    enum { ClassId = 0x7f2 };
    enum Type { Bullet, Buckshot, Rocket, Burst };
    enum { PelletCount = 5 };

    // !DECL 0x00417030 BEGIN
    CShot();
    // !DECL 0x00417030 END
    bool IsExpired() const { return expired; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x004170e0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004170e0 END
    // !DECL 0x004170f0 BEGIN
    // !DECL 0x004170f0 END
    // !DECL 0x00417150 BEGIN
    // !DECL 0x00417150 END
    // !DECL 0x00417160 BEGIN
    // !DECL 0x00417160 END
    // !DECL 0x00417170 BEGIN
    // !DECL 0x00417170 END
    // !DECL 0x00417180 BEGIN
    // !DECL 0x00417180 END
    // !DECL 0x00417190 BEGIN
    // !DECL 0x00417190 END
    // !DECL 0x00417b30 BEGIN
    void CShot_ComputePelletRect(RECT* base, RECT* pellet, int index);
    // !DECL 0x00417b30 END
    // !DECL 0x00417bd0 BEGIN
    virtual void Render();
    // !DECL 0x00417bd0 END
    // !DECL 0x00418f70 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00418f70 END
    // !DECL 0x00418ed0 BEGIN
    // !DECL 0x00418ed0 END
    // !DECL 0x00419b40 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00419b40 END
    // !DECL 0x0041a980 BEGIN
    // !DECL 0x0041a980 END
    // !DECL 0x0041b1d0 BEGIN
    virtual void QueuePlayback(void* queue);
    // !DECL 0x0041b1d0 END
    // !DECL 0x0041de60 BEGIN
    uchar TraceCollision(RECT* destination, CDSRect* previous, uchar* hitSlot);
    // !DECL 0x0041de60 END
    // !DECL 0x0041df60 BEGIN
    virtual void CDSView_SetRect(CDSRect* destination);
    // !DECL 0x0041df60 END
    // !DECL 0x0041edf0 BEGIN
    CShot(const CGaming::ShotOrigin& origin, CGaming* world, uchar direction, uchar owner,
        uchar kind, const CGaming::BulletFrameSet* custom);
    // !DECL 0x0041edf0 END

    // !DECL 0x0041dd70 BEGIN
    void ResolveHit(CGameView* target, CGaming* world);
    // !DECL 0x0041dd70 END
};

STATIC_ASSERT(sizeof(CShot) == 0xb0);

#endif
