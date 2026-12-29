#ifndef _C_GAME_VIEW
#define _C_GAME_VIEW

#include "CDSView.h"
#include "GameEvent.h"
#include "ViewRect.h"
#include "CDynPtrArray.h"

struct PauseEntry {
    enum Kind { Video, Timer, Audio };
    Kind kind;
    void* target;
    // !DECL 0x0041ad80 BEGIN
    static void Append(CDynPtrArray* entries, Kind kind, void* target);
    // !DECL 0x0041ad80 END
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
public:
    enum { ClassId = 0x801 };
    CGameView() { CGameView_InitGamingFields(); }
    uchar GetSlot() const { return slot; }
    CGaming* GetGaming() const { return gaming; }
    uchar GetPickupKind() const { return static_cast<uchar>(reinterpret_cast<uint>(userData)); }
    // !DECL 0x00419530 BEGIN
    bool OverlapsEntity(const CGameView* other) const;
    // !DECL 0x00419530 END
    // !DECL 0x004165b0 BEGIN
    void PostDetach();
    // !DECL 0x004165b0 END
    // !DECL 0x00418fe0 BEGIN
    void SetDepthOffset(int offset);
    // !DECL 0x00418fe0 END
    // !DECL 0x00416f30 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00416f30 END
    // !DECL 0x00417210 BEGIN
    virtual RECT* GetWorldCollisionRect(RECT* result) const;
    // !DECL 0x00417210 END
    // !DECL 0x00416f50 BEGIN
    virtual int GetSpatialBucketKey() const;
    // !DECL 0x00416f50 END
    virtual void Render() {}
    virtual void QueuePlayback(void*) {}
    // !DECL 0x00416480 BEGIN
    // !DECL 0x00416480 END
    // !DECL 0x00418c60 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00418c60 END
    // !DECL 0x00419010 BEGIN
    virtual void CDSView_SetRect(CDSRect* rect);
    // !DECL 0x00419010 END
    // !DECL 0x0041acf0 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x0041acf0 END

    // !DECL 0x00416590 BEGIN
    void CGameView_InitGamingFields();
    // !DECL 0x00416590 END
};
STATIC_ASSERT(sizeof(CGameView) == 0x88);

#endif
