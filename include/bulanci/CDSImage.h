#ifndef _C_D_S_IMAGE
#define _C_D_S_IMAGE

#include "CDSResInfo.h"
#include "CDSClassRegistry.h"
#include "CDynPtrArray.h"
#include "CDSRect.h"
#include "CDSHeapBuffer.h"
#include "CDSRasterBlit.h"

extern ClassRegEntry imageClass;

struct DrawSurfaceDesc;

struct CDSColor {
    union {
        uint value;
        struct {
            uchar blue, green, red, alpha;
        };
    };

    CDSColor(uint pixel) : value(pixel) {}
    CDSColor(const CDSColor& other) : value(other.value) {}

    // !DECL 0x00435c20 BEGIN
    int ColorDistanceL1(CDSColor color) const;
    // !DECL 0x00435c20 END
};
STATIC_ASSERT(sizeof(CDSColor) == 4);

class __declspec(novtable) IDSImage : public IDSInterface {
public:
    enum { InterfaceId = 13 };
    enum { NoColorKey = -1, DefaultColorCount = -1 };

    typedef IDSImage Raster;
    struct Point {
        int x, y;
        Point() : x(0), y(0) {}
        Point(const Point& point) : x(point.x), y(point.y) {}
        Point(int left, int top) : x(left), y(top) {}
        void Set(int left, int top) { x = left; y = top; }
        void Set(const int* point) { x = point[0]; y = point[1]; }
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

    Point dimensions;
    int format, stride;
    int colorKey;
    uchar opacity;
    CDSHeapBuffer pixels, mask;
    CDSRect clip;
    int paletteEntries;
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
        return paletteEntries > 0 && paletteEntries <= CDSRasterBlit::MaxPaletteEntries;
    }
    int GetMaskSize() const { return dimensions.y * dimensions.x; }
    // !DECL 0x00425460 BEGIN
    IDSImage(const Point& size, int type, char packed);
    // !DECL 0x00425460 END
    // !DECL 0x004254f0 BEGIN
    virtual ~IDSImage();
    // !DECL 0x004254f0 END
    // !DECL 0x004255e0 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x004255e0 END

    ODSImage* SubscriberAt(int index) const {
        return static_cast<ODSImage*>(subscribers.entries[index]);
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

    // !DECL 0x00435c70 BEGIN
    static int MapBitCountToFormat(int bitCount);
    // !DECL 0x00435c70 END
    // !DECL 0x00435fe0 BEGIN
    int ComputeBufferSize(char omitPalette);
    // !DECL 0x00435fe0 END
    // !DECL 0x00436020 BEGIN
    bool CDSBmpImage_ValidateStride(char packed);
    // !DECL 0x00436020 END
    // !DECL 0x00436060 BEGIN
    void CDSBmpImage_FillBitmapInfoHeader(BITMAPINFOHEADER* out);
    // !DECL 0x00436060 END
    // !DECL 0x004360d0 BEGIN
    void* GetPaletteBuffer();
    // !DECL 0x004360d0 END
    // !DECL 0x004360f0 BEGIN
    void* GetColorPlane();
    // !DECL 0x004360f0 END
    // !DECL 0x00436110 BEGIN
    CDSColor GetPaletteEntry(int index);
    // !DECL 0x00436110 END
    // !DECL 0x00436130 BEGIN
    uint ReadPixel(int x, int y);
    // !DECL 0x00436130 END
    // !DECL 0x00436160 BEGIN
    bool WritePixel(int x, int y, uint pixel);
    // !DECL 0x00436160 END
    // !DECL 0x004361a0 BEGIN
    CDSColor ReadColor(int x, int y);
    // !DECL 0x004361a0 END
    // !DECL 0x00436210 BEGIN
    int FindNearestPaletteIndex(CDSColor color);
    // !DECL 0x00436210 END
    // !DECL 0x00436270 BEGIN
    bool WriteColor(int x, int y, CDSColor color);
    // !DECL 0x00436270 END
    // !DECL 0x004362f0 BEGIN
    uint ComputeAllocationSize();
    // !DECL 0x004362f0 END
    // !DECL 0x00436310 BEGIN
    void DrawHorizontalLine(int x, int y, int endX, uint color, int alpha);
    // !DECL 0x00436310 END
    // !DECL 0x00436420 BEGIN
    void DrawVerticalLine(int x, int y, int endY, uint color, int alpha);
    // !DECL 0x00436420 END
    // !DECL 0x00436530 BEGIN
    void DrawRectOutline(const RECT* area, uint color, int alpha);
    // !DECL 0x00436530 END
    // !DECL 0x004365f0 BEGIN
    void FillRect(const RECT* area, uint color, int alpha);
    // !DECL 0x004365f0 END
    // !DECL 0x00436750 BEGIN
    void ClearBufferPointers();
    // !DECL 0x00436750 END
    // !DECL 0x00436760 BEGIN
    void ClearMaskPointer();
    // !DECL 0x00436760 END
    // !DECL 0x00436770 BEGIN
    void BlitOpaqueFallback(const RECT& dst, IDSImage* source, const RECT& src);
    // !DECL 0x00436770 END
    // !DECL 0x004368d0 BEGIN
    void BlitDispatch(const RECT* destination, Raster* source, const RECT* sourceBounds, const uint* options);
    // !DECL 0x004368d0 END
    // !DECL 0x00436d50 BEGIN
    void FreeBuffers();
    // !DECL 0x00436d50 END
    // !DECL 0x00436d90 BEGIN
    void BindFromSurfaceDesc(const DrawSurfaceDesc& desc);
    // !DECL 0x00436d90 END
    // !DECL 0x00436e10 BEGIN
    void SetBlitMask(uchar* plane);
    // !DECL 0x00436e10 END
    // !DECL 0x00436e40 BEGIN
    void NotifyDirtyRect(const RECT* areas, uint count);
    // !DECL 0x00436e40 END
    // !DECL 0x00436e80 BEGIN
    void NotifyMove(const Point* delta);
    // !DECL 0x00436e80 END
    // !DECL 0x00436eb0 BEGIN
    void NotifyRegionList(int count, const Region* regions);
    // !DECL 0x00436eb0 END
    // !DECL 0x00436ef0 BEGIN
    void BroadcastFrameTimeHint(ushort time);
    // !DECL 0x00436ef0 END
    // !DECL 0x00436f40 BEGIN
    void CDSImage_Allocate(int width, int height, int type, char packed, int colors);
    // !DECL 0x00436f40 END
    // !DECL 0x00436ff0 BEGIN
    void AllocMaskPlane();
    // !DECL 0x00436ff0 END
    // !DECL 0x00437030 BEGIN
    void CopyMaskPlane(uchar* source);
    // !DECL 0x00437030 END
    // !DECL 0x00437080 BEGIN
    void NotifyDirtyAll();
    // !DECL 0x00437080 END
    // !DECL 0x004370b0 BEGIN
    void NotifySubscribersOnTrackSwitch(IDSImage* replacement);
    // !DECL 0x004370b0 END
};

class CDSImage : public CDSObject, public IDSImage, public IDSReferenced,
                 public IDSStreamable, public IDSResource {
public:
    enum { ClassId = 0x1c };

    struct RasterRef {
        RasterRef() : image(NULL) {}
        explicit RasterRef(CDSObject* resource) : image(NULL) {
            if (resource)
                image = static_cast<Raster*>(resource->CheckedCast(imageInterfaceType.id));
        }
        Raster* AssignResource(CDSObject* next) {
            if (image)
                image->Release();
            if (next)
                image = static_cast<Raster*>(next->CheckedCast(imageInterfaceType.id));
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

    // !DECL 0x00437290 BEGIN
    static void* CreateObject();
    // !DECL 0x00437290 END
    virtual CDSObject* GetOwner();
    // !DECL 0x00425580 BEGIN
    CDSImage() throw() {}
    // !DECL 0x00425580 END
    // !DECL 0x00425620 BEGIN
    CDSImage(const Point& size, int type, char packed);
    // !DECL 0x00425620 END
    // !DECL 0x004256c0 BEGIN
    // !DECL 0x004256c0 END
    // !DECL 0x004255f0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004255f0 END
    // !DECL 0x004322f0 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x004322f0 END
    // !DECL 0x00436c60 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00436c60 END
    // !DECL 0x00437160 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00437160 END
    // !DECL 0x00425600 BEGIN
    // !DECL 0x00425600 END
    // !DECL 0x00425610 BEGIN
    // !DECL 0x00425610 END
    // !DECL 0x00431d90 BEGIN
    // !DECL 0x00431d90 END
    // !DECL 0x00431dc0 BEGIN
    // !DECL 0x00431dc0 END
    // !DECL 0x00431dd0 BEGIN
    // !DECL 0x00431dd0 END
    // !DECL 0x004322d0 BEGIN
    // !DECL 0x004322d0 END
    // !DECL 0x00432320 BEGIN
    // !DECL 0x00432320 END
    // !DECL 0x00437520 BEGIN
    // !DECL 0x00437520 END
    // !DECL 0x00437530 BEGIN
    // !DECL 0x00437530 END
    // !DECL 0x00437540 BEGIN
    // !DECL 0x00437540 END
    // !DECL 0x00437550 BEGIN
    // !DECL 0x00437550 END
    // !DECL 0x004375c0 BEGIN
    // !DECL 0x004375c0 END
};

STATIC_ASSERT(sizeof(CDSImage::Raster) == 0x48);
STATIC_ASSERT(sizeof(CDSImage::RasterRef) == 4);
STATIC_ASSERT(sizeof(CDSImage::Region) == 12);
STATIC_ASSERT(sizeof(CDSImage) == 0x60);

#endif
