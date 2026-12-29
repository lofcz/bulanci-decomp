#ifndef _C_VOLUME
#define _C_VOLUME

#include "CScrollBar.h"
#include "ViewRect.h"
#include "CDSAudioPlayer.h"

class CVolume : public CScrollBar {
    struct AudioPreview {
        CDSAudioPlayer* player;
        AudioPreview() : player(0) {}
        ~AudioPreview() { Release(); }
        CDSAudioPlayer* operator=(CDSAudioPlayer* next) {
            Release();
            return player = next;
        }
        void Release() {
            if (player)
                player->ReleaseObject();
        }
    } preview;
public:
    CVolume() {}
	// !DECL 0x0040be30 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040be30 END
	// !DECL 0x0040be40 BEGIN
    // Deleting destructor and interface adjustments.
    // !DECL 0x0040be40 END
	// !DECL 0x0040be50 BEGIN
    // Deleting destructor and interface adjustments.
    // !DECL 0x0040be50 END
	// !DECL 0x0040be60 BEGIN
    // Deleting destructor and interface adjustments.
    // !DECL 0x0040be60 END
	// !DECL 0x0040be70 BEGIN
    // Deleting destructor and interface adjustments.
    // !DECL 0x0040be70 END
	// !DECL 0x0040e1b0 BEGIN
    CVolume(const ViewRect& bounds, const uint* resources);
    // !DECL 0x0040e1b0 END
	// !DECL 0x0040e230 BEGIN
	/* 40E230 */ void StopAudioPreview();
	// !DECL 0x0040e230 END
	// !DECL 0x0040e270 BEGIN
	/* 40E270 */ virtual void OnMouseUp(const int* point, ushort buttons);
	// !DECL 0x0040e270 END
	// !DECL 0x0040f140 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040f140 END
	// !DECL 0x0040fa70 BEGIN
    virtual ~CVolume();
    // !DECL 0x0040fa70 END
	// !DECL 0x0040fb00 BEGIN
	/* 40FB00 */ virtual void OnMouseDown(const int* point, ushort buttons);
	// !DECL 0x0040fb00 END
	// !DECL 0x0040fc00 BEGIN
    // Deleting destructor and interface adjustments.
    // !DECL 0x0040fc00 END
};
STATIC_ASSERT(sizeof(CVolume) == 0xd0);

#endif
