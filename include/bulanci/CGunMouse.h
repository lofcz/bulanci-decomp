#pragma once

#include "CDSMouse.h"
#include "CDSVideoPlayer.h"
#include "ODSImage.h"

struct CDSPointArray {
protected:
    CDSImage::Point* points;
    int capacity;
public:
    CDSPointArray() : points(NULL), capacity(0) {}
    static void Construct(CDSImage::Point* first, int size);
    void Resize(int size);
    ~CDSPointArray() { Resize(0); }
private:
    CDSPointArray(const CDSPointArray&);
    CDSPointArray& operator=(const CDSPointArray&);
};

struct CGunMouseCoordQueue : CDSPointArray {
private:
    int count;
    int head;
public:
    int GetCount() const { return count; }

    CGunMouseCoordQueue() : count(0), head(0) {}
    void Clear();
    bool Push(const CDSImage::Point& point);
    bool Pop(CDSImage::Point& point);
    bool Reserve(int size);
};

class CGunMouse : public CDSMouse, public ODSImage {
    enum { TrailLength = 30, SamplePeriodMs = 10, OriginX = 2, OriginY = 3 };
    enum { TrackFractionBits = 4, TrackScale = 1 << TrackFractionBits };
    enum { SightColor = 0xff0000, SightOpacity = 0x808080 };
    CDSImage savedRow;
    CDSImage savedColumn;
    CDSImage savedDot;
    CDSImage savedCrosshair;
    CDSImage::Point cursor;
    CDSImage::Point dotPosition;
    CDSImage::Point dotOffset;
    CDSImage::Point pendingOffset;
    CDSVideoPlayer player;
    uint lastSampleMs;
    CDSImage::RasterRef dotAnimation;
    CDSImage::RasterRef crosshair;
    bool hasPendingMove;
    bool active;
    bool dotReady;
    CGunMouseCoordQueue trail;

    void SetCrosshairBounds(CDSRect& area, const IDSImage::Point& size) const {
        area.SetOrigin(cursor.x - size.x / 2, cursor.y - size.y / 2);
        area.SetSize(size);
    }
    void SetDotOrigin(CDSRect& area, const IDSImage::Point& frame) const {
        area.left = dotPosition.x - frame.x / 2 + dotOffset.x;
        area.top = dotPosition.y - frame.y / 2 + dotOffset.y;
    }
public:
    enum { ClassId = 0x7d1 };
    static ClassRegEntry classInfo;

    virtual void OnDirty(IDSImage*, const RECT*, uint) {}
    virtual void OnTrackSwitch(IDSImage*, IDSImage*) {}
    virtual void OnMove(CDSImage::Raster* image, const CDSImage::Point* delta);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
    virtual void Deactivate();
    virtual void Activate();
    virtual void Draw();
    virtual void Erase();
    virtual ~CGunMouse();
    virtual ClassRegEntry* GetObjectClassTable();
    CGunMouse();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CGunMouse) == 0x218);
