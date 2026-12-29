#ifndef _C_PROGRESS_BAR
#define _C_PROGRESS_BAR

#include "CDSView.h"

class CProgressBar : public CDSView {
    uint total;
    uint current;

    static const Vtable progressObject;
    static const void* const progressStream[];
    static const EventVtable progressEvent;
    static const void* const progressUserData[];

public:
    CProgressBar() {
        objectVtable = &progressObject;
        streamableVtable = progressStream;
        eventVtable = &progressEvent;
        userDataVtable = progressUserData;
    }
	// !DECL 0x0040ab90 BEGIN
	/* 40AB90 */ void StoreAndInvalidate(uint value, uint maximum);
	// !DECL 0x0040ab90 END
	// !DECL 0x0040ad80 BEGIN
	/* 40AD80 */ uchar* CProgressBar_GetTypeDescriptor();
	// !DECL 0x0040ad80 END
	// !DECL 0x0040b1f0 BEGIN
	/* 40B1F0 */ void CProgressBar_Render(void* param_1);
	// !DECL 0x0040b1f0 END
	// !DECL 0x0040bd50 BEGIN
	/* 40BD50 */ static CProgressBar* CProgressBar_Allocate();
	// !DECL 0x0040bd50 END
	// !DECL 0x0040df70 BEGIN
	/* 40DF70 */ CProgressBar(RECT area);
	// !DECL 0x0040df70 END
};

#endif
