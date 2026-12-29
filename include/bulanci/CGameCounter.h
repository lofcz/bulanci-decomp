#ifndef _C_GAME_COUNTER
#define _C_GAME_COUNTER

#include "CDSView.h"

class CGameCounter : public CDSView {
    struct ObjectRef {
        CDSObject* object;
        ObjectRef();
        ~ObjectRef();
    };
    ObjectRef counters[2];
    CDSView* children[4];
public:
	// !DECL 0x0040bce0 BEGIN
	virtual ~CGameCounter();
	// !DECL 0x0040bce0 END
	// !DECL 0x0040b140 BEGIN
	/* 40B140 */ void CGameCounter_OnEvent(short param_1, uint param_2);
	// !DECL 0x0040b140 END
	// !DECL 0x0040bc20 BEGIN
	/* 40BC20 */ CGameCounter();
	// !DECL 0x0040bc20 END
	// !DECL 0x0040bca0 BEGIN
	/* 40BCA0 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040bca0 END
	// !DECL 0x0040bcb0 BEGIN
	// !DECL 0x0040bcb0 END
	// !DECL 0x0040bcc0 BEGIN
	// !DECL 0x0040bcc0 END
	// !DECL 0x0040bcd0 BEGIN
	// !DECL 0x0040bcd0 END
	// !DECL 0x0040ef40 BEGIN
	// !DECL 0x0040ef40 END
	// !DECL 0x0040eed0 BEGIN
	static CGameCounter* CreateObject();
	// !DECL 0x0040eed0 END
};
STATIC_ASSERT(sizeof(CGameCounter) == 0x80);

#endif
