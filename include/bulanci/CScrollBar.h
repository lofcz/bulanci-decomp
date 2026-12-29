#pragma once

#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "CDSView.h"
#include "ViewRect.h"

class CScrollBar : public CDSView, public IDSUpdated {
public:
    enum { ClassId = 0x7d5 };

    enum Part { NoPart, FirstArrow, PageBack, Thumb, PageForward, LastArrow };
private:
    enum PartState { Normal, Hover, Pressed, StateCount };
    enum PartImage {
        FirstArrowImage = 0, ThumbImage = StateCount,
        LastArrowImage = 2 * StateCount, ImageCount = 3 * StateCount
    };
    enum { RepeatTimer = 0, InitialDelayMs = 300, MinimumDelayMs = 40, AccelerationMs = 30 };
    enum { TrackWidth = 9, HorizontalTrackGap = 6, VerticalTrackGap = 9 };

    static uint verticalImages[ImageCount];
    static uint horizontalImages[ImageCount];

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

    static int RectWidth(const RECT& area) { return area.right - area.left; }
    static int RectHeight(const RECT& area) { return area.bottom - area.top; }

    static int Clamp(int candidate, int low, int high) {
        const int capped = candidate > high ? high : candidate;
        return low > capped ? low : capped;
    }
public:
    int Value() const { return value; }
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();

    static void DrawHorizontalTrack(IDSImage* image, int x, int y, int endX, int alpha);
    static void DrawVerticalTrack(IDSImage* image, int x, int y, int endY, int alpha);
    void ClearHover();
    virtual void Render();
    Part HitPart(const IDSImage::Point* point);
    void UpdateHover(const IDSImage::Point* point);
    virtual void OnMouseLeave(const IDSImage::Point* point);
    CScrollBar() {}
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnMouseMove(const IDSImage::Point* point);
    static void* __cdecl CreateObject();
    bool HandlePageKeys(uchar key, uchar systemKey);
    virtual void OnTimer(uint index);
    void NudgeOnArrowHold(bool backwards);
    void SetDragMode(Part part, const IDSImage::Point* point);
    bool ReleasePageKeys(uchar key, uchar systemKey);
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
    virtual void OnMouseUp(const IDSImage::Point* point, ushort buttons);
    CScrollBar(ViewRect bounds, const uint* resources);

    int SetValue(int requested);
    void SetRange(int low, int high);
};
STATIC_ASSERT(sizeof(CScrollBar) == 0xcc);
