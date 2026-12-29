#ifndef __GLOBALS
#define __GLOBALS

#include <globals.h>
#include "CDsString.h"

class _Globals {
public:
	// !DECL 0x00402f40 BEGIN
	/* 402F40 */ static int WidgetStateFlags_ToTintColor(ushort flags);
	// !DECL 0x00402f40 END
	// !DECL 0x0040ace0 BEGIN
	static int RandomRange(int lower, int upper);
	// !DECL 0x0040ace0 END
	// !DECL 0x00417950 BEGIN
	/* 417950 */ static void TriggerSoundEffect(int sound, uchar kind, const RECT* bounds);
	// !DECL 0x00417950 END
	// !DECL 0x00422500 BEGIN
	/* 422500 */ static int ComputeSpatialPan(const RECT* bounds);
	// !DECL 0x00422500 END
	// !DECL 0x00430270 BEGIN
	/* 430270 */ static void RaiseStreamException(uint error, IDSStream* stream);
	// !DECL 0x00430270 END
	// !DECL 0x004302e0 BEGIN
	/* 4302E0 */ static void ThrowStreamErrorNoReturn(uint error, IDSStream* stream, uint code);
	// !DECL 0x004302e0 END
	// !DECL 0x00434e30 BEGIN
	/* 434E30 */ static uint CDSGZipStream_Decompress_static(void* output, const void* input, uint* outputSize, uint inputSize);
	// !DECL 0x00434e30 END
	// !DECL 0x00434ee0 BEGIN
	/* 434EE0 */ static uint CDSGZipStream_Compress_static(void* output, const void* input, uint* outputSize, uint inputSize);
	// !DECL 0x00434ee0 END
};

#endif
