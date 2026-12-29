#ifndef _C_SCROLL_BAR
#define _C_SCROLL_BAR

#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "CDSView.h"
#include "ViewRect.h"

class CScrollBar : public CDSView, public IDSUpdated {
public:
    enum { ClassId = 0x7d5 };

    enum Part { NoPart, FirstArrow, PageBack, Thumb, PageForward, LastArrow };
private:
    friend class CListViewer;
    friend class CScroller;
    enum PartState { Normal, Hover, Pressed, StateCount };
    enum PartImage {
        FirstArrowImage = 0, ThumbImage = StateCount,
        LastArrowImage = 2 * StateCount, ImageCount = 3 * StateCount
    };
    enum { RepeatTimer = 0, InitialDelayMs = 300, MinimumDelayMs = 40, AccelerationMs = 30 };
    enum { TrackEdge = 0xb7b7b7, TrackGroove = 0x575757 };
    enum { TrackWidth = 9, HorizontalTrackGap = 6, VerticalTrackGap = 9 };

    CDSImage::RasterRef parts[ImageCount];
    uchar firstArrowState : 2;
    uchar thumbState : 2;
    uchar lastArrowState : 2;
    int minimum, maximum, value;
    int lineStep, pageStep;
    bool horizontal;
    bool pressedByMouse;
    Part pressedPart;
    CDSImage::Point dragOrigin;

    IDSImage* FirstArrowBitmap() const { return parts[FirstArrowImage + firstArrowState]; }
    IDSImage* ThumbBitmap() const { return parts[ThumbImage + thumbState]; }
    IDSImage* LastArrowBitmap() const { return parts[LastArrowImage + lastArrowState]; }

    int Range() const { return maximum - minimum; }
    uchar BackwardKey() const { return horizontal ? VK_LEFT : VK_UP; }
    uchar ForwardKey() const { return horizontal ? VK_RIGHT : VK_DOWN; }
    bool HasHover() const {
        return firstArrowState == Hover || thumbState == Hover || lastArrowState == Hover;
    }

    static int Width(const RECT& area) { return area.right - area.left; }
    static int Height(const RECT& area) { return area.bottom - area.top; }

    static int Clamp(int candidate, int low, int high) {
        const int capped = candidate > high ? high : candidate;
        return low > capped ? low : capped;
    }

public:
    int Value() const { return value; }
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();

    // !DECL 0x00402e80 BEGIN
    static void DrawHorizontalTrack(IDSImage* image, int x, int y, int endX, int alpha);
    // !DECL 0x00402e80 END
    // !DECL 0x00402ee0 BEGIN
    static void DrawVerticalTrack(IDSImage* image, int x, int y, int endY, int alpha);
    // !DECL 0x00402ee0 END
    // !DECL 0x00402f60 BEGIN
    void ClearHover();
    // !DECL 0x00402f60 END
    // !DECL 0x00403530 BEGIN
    virtual void Render();
    // !DECL 0x00403530 END
    // !DECL 0x00403860 BEGIN
    Part HitPart(const int* point);
    // !DECL 0x00403860 END
    // !DECL 0x00403980 BEGIN
    void UpdateHover(const int* point);
    // !DECL 0x00403980 END
    // !DECL 0x00403a80 BEGIN
    virtual void OnMouseLeave(const int* point);
    // !DECL 0x00403a80 END
    // !DECL 0x00404790 BEGIN
    CScrollBar() {}
    // !DECL 0x00404790 END
    // !DECL 0x00404840 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00404840 END
    // !DECL 0x00404850 BEGIN
    // !DECL 0x00404850 END
    // !DECL 0x00404860 BEGIN
    // !DECL 0x00404860 END
    // !DECL 0x00404870 BEGIN
    // !DECL 0x00404870 END
    // !DECL 0x00404880 BEGIN
    // !DECL 0x00404880 END
    // !DECL 0x00404890 BEGIN
    // !DECL 0x00404890 END
    // !DECL 0x00404fe0 BEGIN
    virtual void OnMouseMove(const int* point);
    // !DECL 0x00404fe0 END
    // !DECL 0x004063c0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x004063c0 END
    // !DECL 0x00406430 BEGIN
    // !DECL 0x00406430 END
    // !DECL 0x00405110 BEGIN
    bool HandlePageKeys(uchar key, uchar systemKey);
    // !DECL 0x00405110 END
    // !DECL 0x00406770 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00406770 END
    // !DECL 0x004067c0 BEGIN
    void NudgeOnArrowHold(bool backwards);
    // !DECL 0x004067c0 END
    // !DECL 0x00406810 BEGIN
    void SetDragMode(Part part, const int* point);
    // !DECL 0x00406810 END
    // !DECL 0x004069b0 BEGIN
    bool ReleasePageKeys(uchar key, uchar systemKey);
    // !DECL 0x004069b0 END
    // !DECL 0x00407460 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x00407460 END
    // !DECL 0x004074c0 BEGIN
    virtual void OnMouseUp(const int* point, ushort buttons);
    // !DECL 0x004074c0 END
    // !DECL 0x00408370 BEGIN
    CScrollBar(ViewRect bounds, const uint* resources);
    // !DECL 0x00408370 END

    // !DECL 0x00404f70 BEGIN
    int CScrollBar_SetValue(int requested);
    // !DECL 0x00404f70 END
    // !DECL 0x004051d0 BEGIN
    void CScrollBar_SetScrollRange(int low, int high);
    // !DECL 0x004051d0 END
};
STATIC_ASSERT(sizeof(CScrollBar) == 0xcc);

#endif
