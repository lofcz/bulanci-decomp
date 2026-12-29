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
    static void Append(CDynPtrArray* entries, CDSVideoPlayer* player) { Append(entries, Video, player); }
    static void Append(CDynPtrArray* entries, CDSAudioPlayer* player) { Append(entries, Audio, player); }
    static void Append(CDynPtrArray* entries, IDSUpdated::EventSlot* slot) { Append(entries, Timer, slot); }

private:
    static void Append(CDynPtrArray* entries, Kind kind, void* target);
};
STATIC_ASSERT(sizeof(PauseEntry) == 8);

class CGameView : public CDSView {
    friend class CGaming;
protected:
    bool depthSorted;
    bool active;
    bool fireThrough;
    int depthOffset;
    uchar slot;
    ViewRect collision;
    CGaming* gaming;

public:
    enum { ClassId = 0x801 };
    static ClassRegEntry classInfo;
    CGameView() { InitEntity(); }
    uchar GetSlot() const { return slot; }
    void SetActive(bool enabled) { active = enabled; }
    void SetFireThrough(bool enabled) { fireThrough = enabled; }
    void SetCollisionBounds(const ViewRect& rect) {
        collision = rect;
        active = true;
    }
    CGaming* GetGaming() const { return gaming; }
    uchar GetPickupKind() const { return static_cast<uchar>(userData); }
    void SetPickupKind(uchar kind) { userData = kind; }
    bool OverlapsEntity(const CGameView* other) const;
    void PostDetach();
    void SetDepthOffset(int offset);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual RECT* GetWorldCollisionRect(RECT* result) const;
    virtual int GetDrawDepth() const;
    virtual void Render() {}
    virtual void QueuePlayback(CDynPtrArray*) {}
    static void* __cdecl CreateObject();
    virtual void SetBounds(CDSRect* rect);
    virtual void OnEvent(ushort message, uint first, uint second);

    void InitEntity();
};
STATIC_ASSERT(sizeof(CGameView) == 0x88);
