#ifndef _C_SPELLS
#define _C_SPELLS

#include "CControls.h"

class CSpells : public CDSBitmap {
    uint spellMask;
    uchar player;
    CSpells() {}

public:
	// !DECL 0x00426da0 BEGIN
	/* 426DA0 */ virtual void OnEvent(ushort message, uint value, uint extra);
	// !DECL 0x00426da0 END
	// !DECL 0x004274b0 BEGIN
	/* 4274B0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x004274b0 END
	// !DECL 0x004278c0 BEGIN
	/* 4278C0 */ virtual void Render();
	// !DECL 0x004278c0 END
	// !DECL 0x00427b10 BEGIN
	/* 427B10 */ static void* CreateObject();
	// !DECL 0x00427b10 END

	// !DECL 0x00427d40 BEGIN
	/* 427D40 */ CSpells(int x, int y, uchar playerIndex);
	// !DECL 0x00427d40 END
};

#endif
