#ifndef BULANCI_CGUNMOUSE_H
#define BULANCI_CGUNMOUSE_H

#include "CDSMouse.h"
#include "CDSVideoPlayer.h"
#include "ODSImage.h"

struct CDSPointArray {
protected:
    CDSImage::Point* points;
    int capacity;

public:
    CDSPointArray() : points(NULL), capacity(0) {}
    // !DECL 0x00424400 BEGIN
    static void Construct(CDSImage::Point* first, int size);
    // !DECL 0x00424400 END
    // !DECL 0x004250c0 BEGIN
    void Resize(int size);
    // !DECL 0x004250c0 END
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
    // !DECL 0x00425450 BEGIN
    // !DECL 0x00425450 END
    // !DECL 0x00423ac0 BEGIN
    void Clear();
    // !DECL 0x00423ac0 END
    // !DECL 0x00424370 BEGIN
    bool Push(const CDSImage::Point& point);
    // !DECL 0x00424370 END
    // !DECL 0x004243b0 BEGIN
    bool Pop(CDSImage::Point& point);
    // !DECL 0x004243b0 END
    // !DECL 0x004253d0 BEGIN
    bool Reserve(int size);
    // !DECL 0x004253d0 END
};

class CGunMouse : public CDSMouse, public ODSImage {
    enum { TrailLength = 30, SamplePeriodMs = 10, OriginX = 2, OriginY = 3 };
    enum { TrackFractionBits = 4, TrackScale = 1 << TrackFractionBits };
    enum { SightColor = 0xff0000, SightOpacity = 0x808080, CrosshairImage = 0x100ad };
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

    virtual void OnDirty(IDSImage*, const RECT*, uint) {}
    virtual void OnTrackSwitch(IDSImage*, IDSImage*) {}
    // !DECL 0x00423900 BEGIN
    virtual void OnMove(CDSImage::Raster* image, const CDSImage::Point* delta);
    // !DECL 0x00423900 END
    // !DECL 0x00423bd0 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    // !DECL 0x00423bd0 END
    // !DECL 0x004238e0 BEGIN
    virtual void Deactivate();
    // !DECL 0x004238e0 END
    // !DECL 0x00423b50 BEGIN
    virtual void Activate();
    // !DECL 0x00423b50 END
    // !DECL 0x00424610 BEGIN
    virtual void Draw();
    // !DECL 0x00424610 END
    // !DECL 0x004249b0 BEGIN
    virtual void Erase();
    // !DECL 0x004249b0 END
    // !DECL 0x00425730 BEGIN
    virtual ~CGunMouse();
    // !DECL 0x00425730 END
    // !DECL 0x00425850 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00425850 END
    // !DECL 0x00425860 BEGIN
    // !DECL 0x00425860 END
    // !DECL 0x00426060 BEGIN
    CGunMouse();
    // !DECL 0x00426060 END
    // !DECL 0x004262a0 BEGIN
    // !DECL 0x004262a0 END
    // !DECL 0x00426500 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00426500 END
};
STATIC_ASSERT(sizeof(CGunMouse) == 0x218);

#endif
