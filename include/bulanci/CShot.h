#pragma once

#include "CGameView.h"
#include "CDSImage.h"
#include "IDSUpdated.h"
#include "GameEvent.h"

class CDSCollection;

class CShot : public CGameView, public IDSUpdated {
public:
    enum Type : uchar { Bullet, Buckshot, Rocket, FirstBurstShot };

private:
    static CDSInterfaceLink updatedLink;

    enum { FlightTimer = 0, TravelStep = 40, BuckshotSpreadStep = 5, TraceSteps = 4 };
    CDSImage::Raster* sprite;
    uchar facing;
    uchar shooter;
    Type shotType;
    uchar activePellets;
    bool expired;
    int burstDrift;

public:
    DS_DECLARE_CLASS(CShot);
    enum { PelletCount = 5 };

    CShot();
    bool IsExpired() const { return expired; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    void ComputePelletRect(RECT* base, RECT* pellet, int index);
    virtual void Render();
    virtual void OnTimer(uint index);
    virtual void QueuePlayback(CDynPtrArray* entries);
    bool TraceCollision(RECT* destination, CDSRect* previous, uchar* hitSlot);
    virtual void SetBounds(CDSRect* destination);
    CShot(const POINT& origin, CGaming* world, uchar direction, uchar owner, Type kind,
          const CDSCollection* frames);

    void ResolveHit(CGameView* target, CGaming* world);
};

C_ASSERT(sizeof(CShot) == 0xb0);
