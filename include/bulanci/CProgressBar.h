#ifndef _C_PROGRESS_BAR
#define _C_PROGRESS_BAR

#include "CDSView.h"
#include "ViewRect.h"

class CProgressBar : public CDSView {
    int total;
    int current;

public:
    CProgressBar() {}
	// !DECL 0x0040ab90 BEGIN
	/* 40AB90 */ void StoreAndInvalidate(uint value, uint maximum);
	// !DECL 0x0040ab90 END
	// !DECL 0x0040ad80 BEGIN
	/* 40AD80 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040ad80 END
	// !DECL 0x0040b1f0 BEGIN
	/* 40B1F0 */ virtual void Render();
	// !DECL 0x0040b1f0 END
	// !DECL 0x0040bd50 BEGIN
	/* 40BD50 */ static CProgressBar* CProgressBar_Allocate();
	// !DECL 0x0040bd50 END
	// !DECL 0x0040df70 BEGIN
	/* 40DF70 */ CProgressBar(ViewRect area);
	// !DECL 0x0040df70 END
};

#endif
