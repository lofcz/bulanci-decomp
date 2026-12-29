#ifndef _C_D_S_IMAGE
#define _C_D_S_IMAGE

#include "CDSResInfo.h"
#include "CDSClassRegistry.h"
#include "CDynPtrArray.h"
#include "CDSRect.h"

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
	/* 435C20 */ int ColorDistanceL1(CDSColor color) const;
	// !DECL 0x00435c20 END
};
STATIC_ASSERT(sizeof(CDSColor) == 4);

// 0x4af8b4 is the abstract IDSImage base at offset 4 of both CDSImage and
// CDSJpegImage. Each concrete class supplies its own interface table.
class __declspec(novtable) IDSImage : public IDSInterface {
public:
	typedef IDSImage Raster;
	struct Point {
		int x, y;
		Point() : x(0), y(0) {}
		Point(const Point& point) : x(point.x), y(point.y) {}
		Point(int left, int top) : x(left), y(top) {}
		void Set(int a, int b) { x = a; y = b; }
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
	struct Subscriber {
		virtual void OnDirty(Raster* image, const RECT* area, uint flags) = 0;
		virtual void OnMove(Raster* image, const Point* delta) = 0;
		virtual void OnTrackSwitch(Raster* image, void* track) = 0;
		virtual void OnRegions(Raster* image, int count, const Region* regions) = 0;
		virtual void OnFrameTime(Raster* image, uint time) = 0;
	};

	struct Plane {
		uchar* data;
		Plane() : data(0) {}
		~Plane();
	};

	Point dimensions;
	int format, stride;
	int transparent;
	uchar opacity;
	Plane pixels, mask;
	CDSRect clip;
	int paletteEntries;
	CDynPtrArray subscribers;

	IDSImage() : clip(0, 0, 0, 0) {}
	void SetClip(int width, int height) {
		clip.SetOrigin(0, 0);
		clip.SetCorner(width, height);
	}
	void ResetClip() {
		SetClip(dimensions.x, dimensions.y);
	}
	bool HasPalette() const { return paletteEntries > 0 && paletteEntries <= 256; }
	int GetMaskSize() const { return dimensions.y * dimensions.x; }
	// !DECL 0x00425460 BEGIN
	/* 425460 */ IDSImage(const Point& size, int type, char packed);
	// !DECL 0x00425460 END
	// !DECL 0x004254f0 BEGIN
	/* 4254F0 */ virtual ~IDSImage();
	// !DECL 0x004254f0 END
	// !DECL 0x004255e0 BEGIN
	/* 4255E0 */ virtual uchar* GetInterfaceTypeInfo();
	// !DECL 0x004255e0 END

	Subscriber* SubscriberAt(int index) const {
		return static_cast<Subscriber*>(subscribers.entries[index]);
	}
	void Subscribe(Subscriber* observer) {
		subscribers.Insert(observer, NULL, true);
	}
	void Unsubscribe(Subscriber* observer) {
		int index = subscribers.IndexOf(observer);
		if (index >= 0)
			subscribers.RemoveRange(index, 1);
	}

	// !DECL 0x00435c70 BEGIN
	/* 435C70 */ static int MapBitCountToFormat(int bitCount);
	// !DECL 0x00435c70 END
	// !DECL 0x00435fe0 BEGIN
	/* 435FE0 */ int ComputeBufferSize(char omitPalette);
	// !DECL 0x00435fe0 END
	// !DECL 0x00436020 BEGIN
	/* 436020 */ bool CDSBmpImage_ValidateStride(char packed);
	// !DECL 0x00436020 END
	// !DECL 0x00436060 BEGIN
	/* 436060 */ void CDSBmpImage_FillBitmapInfoHeader(BITMAPINFOHEADER* out);
	// !DECL 0x00436060 END
	// !DECL 0x004360d0 BEGIN
	/* 4360D0 */ void* GetPaletteBuffer();
	// !DECL 0x004360d0 END
	// !DECL 0x004360f0 BEGIN
	/* 4360F0 */ void* GetColorPlane();
	// !DECL 0x004360f0 END
	// !DECL 0x00436110 BEGIN
	/* 436110 */ CDSColor GetPaletteEntry(int index);
	// !DECL 0x00436110 END
	// !DECL 0x00436130 BEGIN
	/* 436130 */ uint ReadPixel(int x, int y);
	// !DECL 0x00436130 END
	// !DECL 0x00436160 BEGIN
	/* 436160 */ bool WritePixel(int x, int y, uint pixel);
	// !DECL 0x00436160 END
	// !DECL 0x004361a0 BEGIN
	/* 4361A0 */ CDSColor ReadColor(int x, int y);
	// !DECL 0x004361a0 END
	// !DECL 0x00436210 BEGIN
	/* 436210 */ int FindNearestPaletteIndex(CDSColor color);
	// !DECL 0x00436210 END
	// !DECL 0x00436270 BEGIN
	/* 436270 */ bool WriteColor(int x, int y, CDSColor color);
	// !DECL 0x00436270 END
	// !DECL 0x004362f0 BEGIN
	/* 4362F0 */ uint ComputeAllocationSize();
	// !DECL 0x004362f0 END
	// !DECL 0x00436310 BEGIN
	/* 436310 */ void DrawHorizontalLine(int x, int y, int endX, uint color, int alpha);
	// !DECL 0x00436310 END
	// !DECL 0x00436420 BEGIN
	/* 436420 */ void DrawVerticalLine(int x, int y, int endY, uint color, int alpha);
	// !DECL 0x00436420 END
	// !DECL 0x00436530 BEGIN
	/* 436530 */ void DrawRectOutline(const RECT* area, uint color, int alpha);
	// !DECL 0x00436530 END
	// !DECL 0x004365f0 BEGIN
	/* 4365F0 */ void FillRect(const RECT* area, uint color, int alpha);
	// !DECL 0x004365f0 END
	// !DECL 0x00436750 BEGIN
	/* 436750 */ void ClearBufferPointers();
	// !DECL 0x00436750 END
	// !DECL 0x00436760 BEGIN
	/* 436760 */ void ClearMaskPointer();
	// !DECL 0x00436760 END
	// !DECL 0x00436770 BEGIN
	/* 436770 */ void BlitOpaqueFallback(const RECT& dst, IDSImage* source, const RECT& src);
	// !DECL 0x00436770 END
	// !DECL 0x004368d0 BEGIN
	/* 4368D0 */ void BlitDispatch(const RECT* destination, Raster* source, const RECT* sourceBounds, const uint* options);
	// !DECL 0x004368d0 END
	// !DECL 0x00436d50 BEGIN
	/* 436D50 */ void FreeBuffers();
	// !DECL 0x00436d50 END
	// !DECL 0x00436d90 BEGIN
	/* 436D90 */ void BindFromSurfaceDesc(const DrawSurfaceDesc& desc);
	// !DECL 0x00436d90 END
	// !DECL 0x00436e10 BEGIN
	/* 436E10 */ void SetBlitMask(uchar* plane);
	// !DECL 0x00436e10 END
	// !DECL 0x00436e40 BEGIN
	/* 436E40 */ void NotifyDirtyRect(const RECT* area, uint flags);
	// !DECL 0x00436e40 END
	// !DECL 0x00436e80 BEGIN
	/* 436E80 */ void NotifyMove(const Point* delta);
	// !DECL 0x00436e80 END
	// !DECL 0x00436eb0 BEGIN
	/* 436EB0 */ void NotifyRegionList(int length, const Region* regions);
	// !DECL 0x00436eb0 END
	// !DECL 0x00436ef0 BEGIN
	/* 436EF0 */ void BroadcastFrameTimeHint(uint time);
	// !DECL 0x00436ef0 END
	// !DECL 0x00436f40 BEGIN
	/* 436F40 */ void CDSImage_Allocate(int w, int h, int type, char packed, int colors);
	// !DECL 0x00436f40 END
	// !DECL 0x00436ff0 BEGIN
	/* 436FF0 */ void AllocMaskPlane();
	// !DECL 0x00436ff0 END
	// !DECL 0x00437030 BEGIN
	/* 437030 */ void CopyMaskPlane(uchar* source);
	// !DECL 0x00437030 END
	// !DECL 0x00437080 BEGIN
	/* 437080 */ void NotifyDirtyAll();
	// !DECL 0x00437080 END
	// !DECL 0x004370b0 BEGIN
	/* 4370B0 */ void NotifySubscribersOnTrackSwitch(void* track);
	// !DECL 0x004370b0 END
};

class CDSImage : public CDSObject, public IDSImage, public IDSReferenced,
                 public IDSStreamable, public IDSResource {
public:
	struct RasterRef {
		Raster* image;

		RasterRef() : image(0) {}
		explicit RasterRef(CDSRegisteredObject* resource) : image(0) {
			if (resource)
				image = static_cast<Raster*>(resource->CheckedCast(DAT_004b826c));
		}
		// Required resources only. At 0x426875 the old reference is released
		// before the null check, and only a non-null input replaces it.
		Raster* AssignResource(CDSRegisteredObject* next) {
			if (image)
				image->Release();
			if (next)
				image = static_cast<Raster*>(next->CheckedCast(DAT_004b826c));
			return image;
		}
		void Clear();
		~RasterRef() { if (image) image->Release(); }
		Raster* operator->() const { return image; }
		operator Raster*() const { return image; }
		RasterRef& operator=(Raster* next) {
			if (image)
				image->Release();
			image = next;
			return *this;
		}

	private:
		RasterRef(const RasterRef&);
		RasterRef& operator=(const RasterRef&);
	};

	virtual CDSObject* GetOwner();
	// !DECL 0x00425580 BEGIN
	/* 425580 */ CDSImage() throw();
	// !DECL 0x00425580 END
	// !DECL 0x00425620 BEGIN
	/* 425620 */ CDSImage(const Point& size, int type, char packed);
	// !DECL 0x00425620 END
	// !DECL 0x004256c0 BEGIN
	/* 4256C0 */ // Generated by VC8 for the implicit virtual destructor.
	// !DECL 0x004256c0 END
	// !DECL 0x004255f0 BEGIN
	/* 4255F0 */ virtual char** GetObjectClassTable();
	// !DECL 0x004255f0 END
	// !DECL 0x004322f0 BEGIN
	/* 4322F0 */ virtual void ReleaseObject();
	// !DECL 0x004322f0 END
	// !DECL 0x00436c60 BEGIN
	/* 436C60 */ virtual void Serialize(IDSStream* stream);
	// !DECL 0x00436c60 END
	// !DECL 0x00437160 BEGIN
	/* 437160 */ virtual void Deserialize(IDSStream* stream);
	// !DECL 0x00437160 END
	// !DECL 0x00425600 BEGIN
	/* 425600 */ // Generated by VC8 for the IDSStreamable owner adjustment.
	// !DECL 0x00425600 END
	// !DECL 0x00425610 BEGIN
	/* 425610 */ // Generated by VC8 for the IDSImage destructor adjustment.
	// !DECL 0x00425610 END
	// !DECL 0x00431d90 BEGIN
	/* 431D90 */ // Generated by VC8 for the IDSReferenced owner adjustment.
	// !DECL 0x00431d90 END
	// !DECL 0x00431dc0 BEGIN
	/* 431DC0 */ // Generated by VC8 for the IDSImage release adjustment.
	// !DECL 0x00431dc0 END
	// !DECL 0x00431dd0 BEGIN
	/* 431DD0 */ // Generated by VC8 for the IDSStreamable release adjustment.
	// !DECL 0x00431dd0 END
	// !DECL 0x004322d0 BEGIN
	/* 4322D0 */ // Generated by VC8 for the IDSResource owner adjustment.
	// !DECL 0x004322d0 END
	// !DECL 0x00432320 BEGIN
	/* 432320 */ // Generated by VC8 for the IDSResource release adjustment.
	// !DECL 0x00432320 END
	// !DECL 0x00437520 BEGIN
	/* 437520 */ // Generated by VC8 for the IDSStreamable destructor adjustment.
	// !DECL 0x00437520 END
	// !DECL 0x00437530 BEGIN
	/* 437530 */ // Generated by VC8 for the IDSResource destructor adjustment.
	// !DECL 0x00437530 END
	// !DECL 0x00437540 BEGIN
	/* 437540 */ // Generated by VC8 for the IDSReferenced destructor adjustment.
	// !DECL 0x00437540 END
	// !DECL 0x00437550 BEGIN
	/* 437550 */ // Generated by VC8 for the IDSReferenced release adjustment.
	// !DECL 0x00437550 END
	// !DECL 0x004375c0 BEGIN
	/* 4375C0 */ // Generated by VC8 for the scalar deleting destructor.
	// !DECL 0x004375c0 END
};

STATIC_ASSERT(sizeof(CDSImage::Raster) == 0x48);
STATIC_ASSERT(sizeof(CDSImage::RasterRef) == 4);
STATIC_ASSERT(sizeof(CDSImage::Region) == 12);
STATIC_ASSERT(sizeof(CDSImage) == 0x60);

#endif
