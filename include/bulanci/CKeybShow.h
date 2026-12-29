#ifndef _C_KEYB_SHOW
#define _C_KEYB_SHOW

#include "CWindow.h"

class CKeybShow : public CWindow {
    CKeybShow() {
        extern const CDSObject::Vtable CKeybShow_vftable;
        extern const void* const CKeybShow_streamable_vftable[];
        extern const EventVtable CKeybShow_event_vftable;
        extern const void* const CKeybShow_userData_vftable[];
        objectVtable = &CKeybShow_vftable;
        streamableVtable = CKeybShow_streamable_vftable;
        eventVtable = &CKeybShow_event_vftable;
        userDataVtable = CKeybShow_userData_vftable;
    }

public:
	// !DECL 0x0040bbf0 BEGIN
	/* 40BBF0 */ uchar* CKeybShow_GetTypeDescriptor();
	// !DECL 0x0040bbf0 END
	// !DECL 0x0040edb0 BEGIN
	/* 40EDB0 */ static CKeybShow* Allocate();
	// !DECL 0x0040edb0 END
};

#endif
