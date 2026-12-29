#pragma once

#include "CGameView.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "CGaming.h"
#include "GameEvent.h"

class CShot : public CGameView, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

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
    static ClassRegEntry classInfo;
    enum Type { Bullet, Buckshot, Rocket, Burst };
    enum { PelletCount = 5 };

    CShot();
    bool IsExpired() const { return expired; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual ClassRegEntry* GetObjectClassTable();
    void ComputePelletRect(RECT* base, RECT* pellet, int index);
    virtual void Render();
    static void* __cdecl CreateObject();
    virtual void OnTimer(uint index);
    virtual void QueuePlayback(CDynPtrArray* entries);
    uchar TraceCollision(RECT* destination, CDSRect* previous, uchar* hitSlot);
    virtual void SetBounds(CDSRect* destination);
    CShot(const POINT& origin, CGaming* world, uchar direction, uchar owner,
        uchar kind, const CDSCollection* frames);

    void ResolveHit(CGameView* target, CGaming* world);
};

STATIC_ASSERT(sizeof(CShot) == 0xb0);
