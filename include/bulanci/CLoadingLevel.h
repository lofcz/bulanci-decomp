#ifndef _C_LOADING_LEVEL
#define _C_LOADING_LEVEL

#include "CWindow.h"

class CLoadingLevel : public CWindow {
    CProgressBar* progress;
public:
    // !DECL 0x0040abc0 BEGIN
    void SetProgress(uint value, uint maximum);
    // !DECL 0x0040abc0 END
	// !DECL 0x0040dfb0 BEGIN
	/* 40DFB0 */ CLoadingLevel();
	// !DECL 0x0040dfb0 END
	// !DECL 0x0040e100 BEGIN
	/* 40E100 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040e100 END
	// !DECL 0x0040e110 BEGIN
	// Implicit destructor.
	// !DECL 0x0040e110 END
	// !DECL 0x0040ef60 BEGIN
	static void* __cdecl CreateObject();
	// !DECL 0x0040ef60 END
};
STATIC_ASSERT(sizeof(CLoadingLevel) == 0x74);

#endif
