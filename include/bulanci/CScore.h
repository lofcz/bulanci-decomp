#ifndef _C_SCORE
#define _C_SCORE

#include "CWindow.h"
#include "CDSAudioPlayer.h"

class CScore : public CWindow {
    struct AudioRef {
        CDSAudioPlayer* player;
        ~AudioRef() {
            if (player) {
                CDSObject* object = reinterpret_cast<CDSObject*>(player);
                object->objectVtable->release(object);
            }
        }
    } audio;
    CScore() { audio.player = 0; }
public:
	// !DECL 0x0040abe0 BEGIN
	/* 40ABE0 */ virtual bool CDSView_OnKeyDown(uchar key, bool repeat);
	// !DECL 0x0040abe0 END
	// !DECL 0x0040bdd0 BEGIN
	/* 40BDD0 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040bdd0 END
	// !DECL 0x0040e120 BEGIN
	/* 40E120 */ ~CScore();
	// !DECL 0x0040e120 END
	// !DECL 0x0040efd0 BEGIN
	/* 40EFD0 */ static CScore* Create();
	// !DECL 0x0040efd0 END

	// !DECL 0x00411010 BEGIN
	/* 411010 */ uchar CScore_ctor(uchar param_1);
	// !DECL 0x00411010 END
};

#endif
