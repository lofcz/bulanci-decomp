#ifndef _C_D_S_ANIM
#define _C_D_S_ANIM

#include "CDSVideoPlayer.h"

class IDSBitmap;

class IDSAnim : public IDSInterface {
protected:
    IDSBitmap* bitmap;
    CDSObject::VirtualBase* owner;
    uint playbackFlags;
    CDSVideoPlayer player;

public:
    IDSAnim() : bitmap(0), owner(0), playbackFlags(0) {}
    IDSAnim(CDSImage* image, int track);
    void BindOwner(CDSObject::VirtualBase* object);
    void SetTrack(int track, int flags, uint* palette);
    void OnShow(uchar shown);
    void PauseIfPlaying();
    void SetStopFrame(uint index);
};

STATIC_ASSERT(sizeof(IDSAnim) == 0x58);

class CDSAnim {
public:
	// !DECL 0x00439470 BEGIN
	/* 439470 */ void* DefaultCtor(void* param_1, uint param_2);
	// !DECL 0x00439470 END
	// !DECL 0x00439510 BEGIN
	/* 439510 */ uchar* GetTypeInfo();
	// !DECL 0x00439510 END
	// !DECL 0x00439560 BEGIN
	/* 439560 */ void* ParameterizedCtor(int param_1, int param_2, int* param_3, int param_4);
	// !DECL 0x00439560 END
};

#endif
