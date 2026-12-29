#ifndef _C_SCROLL_BAR
#define _C_SCROLL_BAR

#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "CDSView.h"
#include "ViewRect.h"

// src: RTTI CScrollBar receives input through CDSView and repeats through IDSUpdated.
class CScrollBar : public CDSView, public IDSUpdated {
public:
	enum Part { NoPart, FirstArrow, PageBack, Thumb, PageForward, LastArrow };
private:
	friend class CListViewer;
	friend class CScroller;
	enum PartImage { FirstArrowImage, ThumbImage = 3, LastArrowImage = 6, ImageCount = 9 };
	CDSImage::RasterRef parts[ImageCount];
	uchar partStates;
	int minimum, maximum, value;
	int lineStep, pageStep;
	bool horizontal;
	bool mouseDown;
	Part pressed;
	CDSImage::Point dragOrigin;

	IDSImage* FirstArrowBitmap() const { return parts[FirstArrowImage + (partStates & 3)]; }
	IDSImage* ThumbBitmap() const { return parts[ThumbImage + ((partStates >> 2) & 3)]; }
	IDSImage* LastArrowBitmap() const { return parts[LastArrowImage + ((partStates >> 4) & 3)]; }

	enum Key { Control = 0x11, Left = 0x25, Up, Right, Down };
	uchar BackwardKey() const { return horizontal ? Left : Up; }
	uchar ForwardKey() const { return horizontal ? Right : Down; }
	bool HasHover() const {
		return (partStates & 0x03) == 0x01 || (partStates & 0x0c) == 0x04 ||
		       (partStates & 0x30) == 0x10;
	}

	static int Width(const RECT& area) { return area.right - area.left; }
	static int Height(const RECT& area) { return area.bottom - area.top; }

	static int Clamp(int candidate, int low, int high) {
		const int capped = candidate > high ? high : candidate;
		return low > capped ? low : capped;
	}

public:
	int Value() const { return value; }
	virtual CDSClassRegistry* GetInterfaceTypeInfo();
	virtual CDSObject* GetOwner();
	virtual void ReleaseObject();

	// !DECL 0x00402e80 BEGIN
	/* 402E80 */ static void DrawHorizontalTrack(IDSImage* image, int x, int y, int endX, int alpha);
	// !DECL 0x00402e80 END
	// !DECL 0x00402ee0 BEGIN
	/* 402EE0 */ static void DrawVerticalTrack(IDSImage* image, int x, int y, int endY, int alpha);
	// !DECL 0x00402ee0 END
	// !DECL 0x00402f60 BEGIN
	/* 402F60 */ void ClearHover();
	// !DECL 0x00402f60 END
	// !DECL 0x00403530 BEGIN
	/* 403530 */ virtual void Render();
	// !DECL 0x00403530 END
	// !DECL 0x00403860 BEGIN
	/* 403860 */ Part HitPart(const int* point);
	// !DECL 0x00403860 END
	// !DECL 0x00403980 BEGIN
	/* 403980 */ void UpdateHover(const int* point);
	// !DECL 0x00403980 END
	// !DECL 0x00403a80 BEGIN
	/* 403A80 */ virtual void OnMouseLeave(const int* point);
	// !DECL 0x00403a80 END
	// !DECL 0x00404790 BEGIN
	/* 404790 */ CScrollBar();
	// !DECL 0x00404790 END
	// !DECL 0x00404840 BEGIN
	/* 404840 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00404840 END
	// !DECL 0x00404850 BEGIN
	// Deleting destructor for IDSUpdated.
	// !DECL 0x00404850 END
	// !DECL 0x00404860 BEGIN
	// Deleting destructor for IDSEventHandler.
	// !DECL 0x00404860 END
	// !DECL 0x00404870 BEGIN
	// Deleting destructor for IDSUserData.
	// !DECL 0x00404870 END
	// !DECL 0x00404880 BEGIN
	// Deleting destructor for IDSStreamable.
	// !DECL 0x00404880 END
	// !DECL 0x00404890 BEGIN
	// Implicit virtual destructor.
	// !DECL 0x00404890 END
	// !DECL 0x00404fe0 BEGIN
	/* 404FE0 */ virtual void OnMouseMove(const int* point);
	// !DECL 0x00404fe0 END
	// !DECL 0x004063c0 BEGIN
	/* 4063C0 */ static void* __cdecl CreateObject();
	// !DECL 0x004063c0 END
	// !DECL 0x00406430 BEGIN
	// Primary scalar deleting destructor.
	// !DECL 0x00406430 END
	// !DECL 0x00405110 BEGIN
	/* 405110 */ bool HandlePageKeys(uchar key, uchar flags);
	// !DECL 0x00405110 END
	// !DECL 0x00406770 BEGIN
	/* 406770 */ virtual void OnTimer(uint index);
	// !DECL 0x00406770 END
	// !DECL 0x004067c0 BEGIN
	/* 4067C0 */ void NudgeOnArrowHold(bool backwards);
	// !DECL 0x004067c0 END
	// !DECL 0x00406810 BEGIN
	/* 406810 */ void SetDragMode(Part part, const int* point);
	// !DECL 0x00406810 END
	// !DECL 0x004069b0 BEGIN
	/* 4069B0 */ bool ReleasePageKeys(uchar key, uchar flags);
	// !DECL 0x004069b0 END
	// !DECL 0x00407460 BEGIN
	/* 407460 */ virtual void OnMouseDown(const int* point, ushort buttons);
	// !DECL 0x00407460 END
	// !DECL 0x004074c0 BEGIN
	/* 4074C0 */ virtual void OnMouseUp(const int* point, ushort buttons);
	// !DECL 0x004074c0 END
	// !DECL 0x00408370 BEGIN
	/* 408370 */ CScrollBar(ViewRect bounds, const uint* resources);
	// !DECL 0x00408370 END

	// !DECL 0x00404f70 BEGIN
	/* 404F70 */ int CScrollBar_SetValue(int requested);
	// !DECL 0x00404f70 END
	// !DECL 0x004051d0 BEGIN
	/* 4051D0 */ void CScrollBar_SetScrollRange(int low, int high);
	// !DECL 0x004051d0 END
};
STATIC_ASSERT(sizeof(CScrollBar) == 0xcc);

#endif
