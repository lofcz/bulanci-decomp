#pragma once

#include "CDSView.h"
#include "GameEvent.h"
#include "ViewRect.h"
#include "CDynPtrArray.h"
#include "CDSUpdatedItem.h"

class CDSVideoPlayer;
class CDSAudioPlayer;

struct PauseEntry {
    enum Kind { Video, Timer, Audio };
    Kind kind;
    void* target;

    CDSVideoPlayer* VideoPlayer() const { return static_cast<CDSVideoPlayer*>(target); }
    CDSAudioPlayer* AudioPlayer() const { return static_cast<CDSAudioPlayer*>(target); }
    IDSUpdated::EventSlot* TimerSlot() const { return static_cast<IDSUpdated::EventSlot*>(target); }
    static void Append(CDynPtrArray* entries, Kind kind, void* target);
};
STATIC_ASSERT(sizeof(PauseEntry) == 8);

class CGameView : public CDSView {
    friend class CGaming;
    friend class CShot;
    friend class CLevelScript;
protected:
    bool depthSorted;
    bool active;
    bool fireThrough;
    int depthOffset;
    uchar slot;
    ViewRect collision;
    CGaming* gaming;

    CGameView* NextEntity() { return static_cast<CGameView*>(nextSibling()); }
    CGameView* PreviousEntity() { return static_cast<CGameView*>(previousSibling()); }
public:
    enum { ClassId = 0x801 };
    CGameView() { CGameView_InitGamingFields(); }
    uchar GetSlot() const { return slot; }
    CGaming* GetGaming() const { return gaming; }
    uchar GetPickupKind() const { return static_cast<uchar>(reinterpret_cast<uint>(userData)); }
    bool OverlapsEntity(const CGameView* other) const;
    void PostDetach();
    void SetDepthOffset(int offset);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual RECT* GetWorldCollisionRect(RECT* result) const;
    virtual int GetSpatialBucketKey() const;
    virtual void Render() {}
    virtual void QueuePlayback(CDynPtrArray*) {}
    static void* __cdecl CreateObject();
    virtual void CDSView_SetRect(CDSRect* rect);
    virtual void OnEvent(ushort message, uint first, uint second);

    void CGameView_InitGamingFields();
};
STATIC_ASSERT(sizeof(CGameView) == 0x88);
