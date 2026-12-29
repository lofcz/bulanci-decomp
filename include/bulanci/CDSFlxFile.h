#ifndef _C_D_S_FLX_FILE
#define _C_D_S_FLX_FILE

#include "CDSImage.h"

class CDSFlxFile {
public:
	struct Sequence {
		const void* vtable;
		int width, height, format;
		uint duration, lastFrame;

		void SetTiming(uint milliseconds, uint finalFrame) {
			duration = milliseconds;
			lastFrame = finalFrame;
		}

		// !DECL 0x00432b60 BEGIN
		/* 432B60 */ void CloseStream();
		// !DECL 0x00432b60 END
	};

	struct StreamHost {
		const void* vtable;
		// !DECL 0x00432ac0 BEGIN
		/* 432AC0 */ void BindStream(IDSStream* source);
		// !DECL 0x00432ac0 END
	};

	const void* vtable;
	Sequence sequence;
	const void* referencedVtable;
	int refs;
	StreamHost streamHost;
	const void* resourceVtable;
	void* chain;
	longlong bodyPosition;
	IDSStream* stream;
	uchar* data;
	uint firstFrameOffset, dataSize, frameSize;
	int transparent;

	CDSFlxFile();

	// !DECL 0x00432740 BEGIN
	/* 432740 */ static uchar DecodeRleColor(int param_1, ushort* param_2, uchar* param_3);
	// !DECL 0x00432740 END
	// !DECL 0x00432780 BEGIN
	/* 432780 */ static uchar DecodeDeltaColor(int param_1, ushort* param_2, uchar* param_3);
	// !DECL 0x00432780 END
	// !DECL 0x004327e0 BEGIN
	/* 4327E0 */ static void DecodeCopyColor(size_t bytes, void* source, void* destination);
	// !DECL 0x004327e0 END
	// !DECL 0x00432800 BEGIN
	/* 432800 */ static uchar DecodePaletteRgb(int param_1, uchar* param_2, ushort* param_3);
	// !DECL 0x00432800 END
	// !DECL 0x00432840 BEGIN
	/* 432840 */ void ResetCursor(uint* cursor, uint trackTime);
	// !DECL 0x00432840 END
	// !DECL 0x00432850 BEGIN
	/* 432850 */ static void DecodeRegionList(size_t bytes, const uchar* source, CDSImage::Raster* image);
	// !DECL 0x00432850 END
	// !DECL 0x004328e0 BEGIN
	/* 4328E0 */ uchar* GetClassRegistry();
	// !DECL 0x004328e0 END
	// !DECL 0x004328f0 BEGIN
	/* 4328F0 */ uchar CDSFlxFile_Sub1cDtor(uchar param_1);
	// !DECL 0x004328f0 END
	// !DECL 0x00432900 BEGIN
	/* 432900 */ uchar CDSFlxFile_Sub20ChainOp(int param_1);
	// !DECL 0x00432900 END
	// !DECL 0x00432910 BEGIN
	/* 432910 */ uchar CDSFlxFile_Sub04Dtor(uchar param_1);
	// !DECL 0x00432910 END
	// !DECL 0x00432920 BEGIN
	/* 432920 */ uchar CDSFlxFile_Sub24Dtor(uchar param_1);
	// !DECL 0x00432920 END
	// !DECL 0x00432930 BEGIN
	/* 432930 */ uchar CDSFlxFile_Sub24ChainOp(int param_1);
	// !DECL 0x00432930 END
	// !DECL 0x00432940 BEGIN
	/* 432940 */ uchar CDSFlxFile_Sub28Dtor(uchar param_1);
	// !DECL 0x00432940 END
	// !DECL 0x00432950 BEGIN
	/* 432950 */ void ReleaseRef();
	// !DECL 0x00432950 END
	// !DECL 0x00432980 BEGIN
	/* 432980 */ uchar CDSFlxFile_Sub1cRelease(int param_1);
	// !DECL 0x00432980 END
	// !DECL 0x00432990 BEGIN
	/* 432990 */ uchar CDSFlxFile_Sub04Release(int param_1);
	// !DECL 0x00432990 END
	// !DECL 0x004329a0 BEGIN
	/* 4329A0 */ uchar CDSFlxFile_Sub24Release(int param_1);
	// !DECL 0x004329a0 END
	// !DECL 0x004329b0 BEGIN
	/* 4329B0 */ uchar CDSFlxFile_Sub28Release(int param_1);
	// !DECL 0x004329b0 END
	// !DECL 0x004329c0 BEGIN
	/* 4329C0 */ uchar DestructInPlace(uint* param_1);
	// !DECL 0x004329c0 END
	// !DECL 0x00432a50 BEGIN
	/* 432A50 */ static CDSFlxFile* CreateObject();
	// !DECL 0x00432a50 END
	// !DECL 0x00432aa0 BEGIN
	/* 432AA0 */ void* ScalarDeletingDtor(uchar param_1);
	// !DECL 0x00432aa0 END
	// !DECL 0x00432be0 BEGIN
	/* 432BE0 */ uchar CreateBoundClone(void* param_1);
	// !DECL 0x00432be0 END
	// !DECL 0x00432c60 BEGIN
	/* 432C60 */ void DecodeFrame(uint* param_1, uchar param_2);
	// !DECL 0x00432c60 END
};

STATIC_ASSERT(sizeof(CDSFlxFile) == 0x50);

#endif
