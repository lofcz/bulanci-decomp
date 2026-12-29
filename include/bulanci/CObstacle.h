#ifndef _C_OBSTACLE
#define _C_OBSTACLE

#include "CGameView.h"

class CObstacle : public CGameView {
public:
	// !DECL 0x00416f60 BEGIN
	/* 416F60 */ CObstacle();
	// !DECL 0x00416f60 END
	// !DECL 0x00416fb0 BEGIN
	/* 416FB0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00416fb0 END
	// !DECL 0x00416fc0 BEGIN
	/* 416FC0 */ explicit CObstacle(const RECT& rect);
	// !DECL 0x00416fc0 END
	// !DECL 0x00418d00 BEGIN
	/* 418D00 */ static void* __cdecl CreateObject();
	// !DECL 0x00418d00 END
};

STATIC_ASSERT(sizeof(CObstacle) == 0x88);

#endif
