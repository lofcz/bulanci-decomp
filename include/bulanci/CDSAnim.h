#ifndef _C_D_S_ANIM
#define _C_D_S_ANIM

#include "CDSVideoPlayer.h"

class IDSBitmap;

// IDSAnim exists only as a secondary interface on the animated views.
class __declspec(novtable) IDSAnim : public IDSInterface {
protected:
    IDSBitmap* bitmap;
    CDSObject::VirtualBase* owner;
    uint playbackFlags;
    CDSVideoPlayer player;

public:
    IDSAnim() : bitmap(0), owner(0), playbackFlags(0) {}
    IDSAnim(CDSImage* image, int track);
    // !DECL 0x00439270 BEGIN
    void BindOwner(CDSObject::VirtualBase* object);
    // !DECL 0x00439270 END
    void SetTrack(int track, int flags, uint* palette);
    // !DECL 0x00438fe0 BEGIN
    void OnShow(uchar shown);
    // !DECL 0x00438fe0 END
    // !DECL 0x00438fb0 BEGIN
    void PauseIfPlaying();
    // !DECL 0x00438fb0 END
    // !DECL 0x00438fd0 BEGIN
    void SetStopFrame(uint index);
    // !DECL 0x00438fd0 END
    // !DECL 0x004390d0 BEGIN
    void SetTimelineActive(uchar repeat);
    // !DECL 0x004390d0 END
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
