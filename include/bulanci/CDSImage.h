#pragma once

#include "CDSResInfo.h"
#include "CDSClassRegistry.h"
#include "CDynPtrArray.h"
#include "CDSRect.h"
#include "CDSHeapBuffer.h"
#include "CDSRasterBlit.h"
#include <dxsdk_feb2007/Include/ddraw.h>

class ODSImage;

struct CDSColor {
    union {
        uint value;
        struct {
            uchar blue, green, red, alpha;
        };
    };

    CDSColor(uint pixel) : value(pixel) {}
    CDSColor(const CDSColor& other) : value(other.value) {}

    int ColorDistanceL1(CDSColor color) const;
};
STATIC_ASSERT(sizeof(CDSColor) == 4);

class __declspec(novtable) IDSImage : public IDSInterface {
public:
    enum { InterfaceId = 13 };
    static CDSClassRegistry interfaceInfo;
    enum { NoColorKey = -1, DefaultColorCount = -1 };

    typedef IDSImage Raster;
    struct Point {
        int x, y;
        Point() : x(0), y(0) {}
        Point(const Point& point) : x(point.x), y(point.y) {}
        Point(int left, int top) : x(left), y(top) {}
        void Set(int left, int top) { x = left; y = top; }
        bool operator!=(const Point& point) const {
            return x != point.x || y != point.y;
        }
        Point& operator=(const Point& point) {
            x = point.x;
            y = point.y;
            return *this;
        }
    };
    struct Region {
        uchar id;
        Point position;
    };

    struct BlitOptions {
        enum Flags {
            OverrideKey = 1, OverrideOpacity = 4, OverridePalette = 8,
            ForceFallback = 0x10, OverrideMask = 0x20
        };
        uint flags;
        uint opacity;
        int colorKey;
        const uchar* mask;
        const uint* palette;
    };

    Point dimensions;
    CDSRasterBlit::Format format;
    int stride;
    int colorKey;
    uchar opacity;
    CDSHeapBuffer pixels, mask;
    CDSRect clip;
    int colorCount;
    CDynPtrArray subscribers;

    IDSImage() : clip(0, 0, 0, 0) {}
    void SetClip(int width, int height) {
        clip.SetOrigin(0, 0);
        clip.SetCorner(width, height);
    }
    void SetClip(const CDSRect& limit) {
        ResetClip();
        clip.Intersect(limit);
    }
    void ResetClip() {
        SetClip(dimensions.x, dimensions.y);
    }
    bool HasPalette() const {
        return colorCount > 0 && colorCount <= CDSRasterBlit::MaxPaletteEntries;
    }
    int GetMaskSize() const { return dimensions.y * dimensions.x; }
    IDSImage(const Point& size, CDSRasterBlit::Format type, bool packed);
    virtual ~IDSImage();
    virtual CDSClassRegistry* GetInterfaceTypeInfo();

    ODSImage* SubscriberAt(int index) const {
        return subscribers.Get<ODSImage>(index);
    }
    void Subscribe(ODSImage* observer) {
        subscribers.Insert(observer, NULL, true);
    }
    void Unsubscribe(ODSImage* observer) {
        CDynPtrArray& observers = subscribers;
        const int index = observers.IndexOf(observer);
        if (index >= 0)
            observers.RemoveRange(index, 1);
    }

    static CDSRasterBlit::Format MapBitCountToFormat(int bitCount);
    int ComputeBufferSize(bool omitPalette);
    bool ValidateStride(bool packed);
    void FillBitmapInfoHeader(BITMAPINFOHEADER* out);
    uint* GetPaletteEntries();
    uchar* GetColorPlane();
    CDSColor GetPaletteEntry(int index);
    uint ReadPixel(int x, int y);
    bool WritePixel(int x, int y, uint pixel);
    CDSColor ReadColor(int x, int y);
    int FindNearestPaletteIndex(CDSColor color);
    bool WriteColor(int x, int y, CDSColor color);
    uint ComputeAllocationSize();
    void DrawHorizontalLine(int x, int y, int endX, uint color, int alpha);
    void DrawVerticalLine(int x, int y, int endY, uint color, int alpha);
    void DrawRectOutline(const RECT* area, uint color, int alpha);
    void FillRect(const RECT* area, uint color, int alpha);
    void ClearBufferPointers();
    void ClearMaskPointer();
    void BlitOpaqueFallback(const RECT& dst, IDSImage* source, const RECT& src);
    void BlitDispatch(const RECT* destination, Raster* source, const RECT* sourceBounds, const BlitOptions* options);
    void FreeBuffers();
    void BindFromSurfaceDesc(const DDSURFACEDESC& desc);
    void SetBlitMask(uchar* plane);
    void NotifyDirtyRect(const RECT* areas, uint count);
    void NotifyMove(const Point* delta);
    void NotifyRegionList(int count, const Region* regions);
    void BroadcastFrameMarker(ushort marker);
    void Allocate(int width, int height, CDSRasterBlit::Format type, bool packed, int colors);
    void AllocMaskPlane();
    void CopyMaskPlane(uchar* source);
    void NotifyDirtyAll();
    void NotifySubscribersOnTrackSwitch(IDSImage* replacement);
};

class CDSImage : public CDSObject, public IDSImage, public IDSReferenced,
                 public IDSStreamable, public IDSResource {
    static CDSInterfaceLink imageLink;
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

public:
    enum { ClassId = 0x1c };
    static ClassRegEntry classInfo;

    struct RasterRef {
        RasterRef() : image(NULL) {}
        explicit RasterRef(CDSObject* resource) : image(NULL) {
            if (resource)
                image = resource->CheckedCast<Raster>(IDSImage::interfaceInfo);
        }
        Raster* AssignResource(CDSObject* next) {
            if (image)
                image->Release();
            if (next)
                image = next->CheckedCast<Raster>(IDSImage::interfaceInfo);
            return image;
        }
        void Clear();
        void TransferTo(RasterRef& destination) {
            destination = image;
            image = NULL;
        }
        ~RasterRef() {
            if (image)
                image->Release();
        }
        Raster* operator->() const { return image; }
        operator Raster*() const { return image; }
        RasterRef& operator=(Raster* next) {
            if (image)
                image->Release();
            image = next;
            return *this;
        }
    private:
        Raster* image;

        RasterRef(const RasterRef&);
        RasterRef& operator=(const RasterRef&);
    };

    static void* CreateObject();
    virtual CDSObject* GetOwner();
    CDSImage() throw() {}
    CDSImage(const Point& size, CDSRasterBlit::Format type, bool packed);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();
    virtual void Serialize(IDSStream* stream);
    virtual void Deserialize(IDSStream* stream);
};

STATIC_ASSERT(sizeof(CDSRasterBlit::Format) == 4);
STATIC_ASSERT(sizeof(CDSImage::Raster) == 0x48);
STATIC_ASSERT(sizeof(CDSImage::RasterRef) == 4);
STATIC_ASSERT(sizeof(CDSImage::Region) == 12);
STATIC_ASSERT(sizeof(CDSImage::BlitOptions) == 20);
STATIC_ASSERT(sizeof(CDSImage) == 0x60);
