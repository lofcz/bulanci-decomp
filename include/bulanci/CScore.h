#ifndef _C_SCORE
#define _C_SCORE

#include "CWindow.h"
#include "CDSAudioPlayer.h"

class CScore : public CWindow {
    struct AudioRef {
        CDSAudioPlayer* player;
        AudioRef() : player(0) {}
        ~AudioRef() {
            if (player)
                player->ReleaseObject();
        }
    } audio;
    struct RankedPlayer { uchar slot; int score; };
    CScore() {}
public:
	// !DECL 0x0040abd0 BEGIN
	/* 40ABD0 */ static int __cdecl ComparePlayers(const void* left, const void* right);
	// !DECL 0x0040abd0 END
	// !DECL 0x0040abe0 BEGIN
	/* 40ABE0 */ virtual bool CDSView_OnKeyDown(uchar key, bool repeat);
	// !DECL 0x0040abe0 END
	// !DECL 0x0040bdd0 BEGIN
	/* 40BDD0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040bdd0 END
	// !DECL 0x0040bde0 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040bde0 END
	// !DECL 0x0040bdf0 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040bdf0 END
	// !DECL 0x0040be00 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040be00 END
	// !DECL 0x0040e120 BEGIN
	/* 40E120 */ ~CScore();
	// !DECL 0x0040e120 END
	// !DECL 0x0040efd0 BEGIN
	/* 40EFD0 */ static void* __cdecl Create();
	// !DECL 0x0040efd0 END
	// !DECL 0x0040f070 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040f070 END

	// !DECL 0x00411010 BEGIN
	/* 411010 */ explicit CScore(CGame* game);
	// !DECL 0x00411010 END
};

#endif
