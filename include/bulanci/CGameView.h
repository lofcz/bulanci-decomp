#ifndef _C_GAME_VIEW
#define _C_GAME_VIEW

#include "CDSView.h"
#include "ViewRect.h"
#include "CDynPtrArray.h"

struct PauseEntry {
    enum Kind { Video, Timer, Audio };
    Kind kind;
    void* target;
    // !DECL 0x0041ad80 BEGIN
    /* 41AD80 */ static void Append(CDynPtrArray* entries, Kind kind, void* target);
    // !DECL 0x0041ad80 END
};
STATIC_ASSERT(sizeof(PauseEntry) == 8);

class CGameView : public CDSView {
    friend class CGaming;
    friend class CShot;
    friend class CLevelScript;
protected:
    uchar state68;
    uchar active;
    uchar state6A;
    uchar state6B;
    int depthOffset;
    uchar slot;
    uchar unknown71[3];
    ViewRect collision;
    CGaming* gaming;
public:
    CGameView() { CGameView_InitGamingFields(); }
    uchar GetSlot() const { return slot; }
    CGaming* GetGaming() const { return gaming; }
    uchar GetPickupKind() const { return static_cast<uchar>(reinterpret_cast<uint>(userData)); }
	// !DECL 0x00419530 BEGIN
	/* 419530 */ bool OverlapsEntity(const CGameView* other) const;
	// !DECL 0x00419530 END
	// !DECL 0x004165b0 BEGIN
	/* 4165B0 */ void PostDetach();
	// !DECL 0x004165b0 END
	// !DECL 0x00418fe0 BEGIN
	/* 418FE0 */ void SetDepthOffset(int offset);
	// !DECL 0x00418fe0 END
	// !DECL 0x00416f30 BEGIN
	/* 416F30 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00416f30 END
	// !DECL 0x00417210 BEGIN
	/* 417210 */ virtual RECT* GetWorldCollisionRect(RECT* result) const;
	// !DECL 0x00417210 END
	// !DECL 0x00416f50 BEGIN
	/* 416F50 */ virtual int GetSpatialBucketKey() const;
	// !DECL 0x00416f50 END
    virtual void Render() {}
    virtual void QueuePlayback(void*) {}
    // !DECL 0x00416480 BEGIN
    /* 416480 */ // Implicit virtual destructor.
    // !DECL 0x00416480 END
	// !DECL 0x00418c60 BEGIN
	/* 418C60 */ static void* __cdecl CreateObject();
	// !DECL 0x00418c60 END
	// !DECL 0x00419010 BEGIN
	/* 419010 */ virtual void CDSView_SetRect(CDSRect* rect);
	// !DECL 0x00419010 END
	// !DECL 0x0041acf0 BEGIN
	/* 41ACF0 */ virtual void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x0041acf0 END

	// !DECL 0x00416590 BEGIN
	/* 416590 */ void CGameView_InitGamingFields();
	// !DECL 0x00416590 END
};
STATIC_ASSERT(sizeof(CGameView) == 0x88);

#endif
