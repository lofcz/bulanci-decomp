#ifndef _C_D_S_IMAGE
#define _C_D_S_IMAGE

#include "IDSInterface.h"
#include "CDynPtrArray.h"

class IDSStream;

class CDSImage {
public:
	struct Raster;
	struct Point {
		int x, y;
		Point() : x(0), y(0) {}
		Point(const Point& point) : x(point.x), y(point.y) {}
		Point(int left, int top) : x(left), y(top) {}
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

	// RTTI identifies IDSImage at +4. The stream host at +0x54 also
	// subtracts 0x50 before passing this subobject to the raster methods.
	struct Raster {
		const void* vtable;
		int width, height, format, stride;
		int transparent;
		uchar opacity;
		uchar* pixels;
		uchar* mask;
		int bounds[4];
		int paletteEntries;
		CDynPtrArray subscribers;

		void Release() { reinterpret_cast<IDSInterface*>(this)->Release(); }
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
		/* 436110 */ uint* GetPaletteEntry(uint* out, int index);
		// !DECL 0x00436110 END
		// !DECL 0x004362f0 BEGIN
		/* 4362F0 */ uint ComputeAllocationSize();
		// !DECL 0x004362f0 END
		// !DECL 0x00436750 BEGIN
		/* 436750 */ void ClearBufferPointers();
		// !DECL 0x00436750 END
		// !DECL 0x00436760 BEGIN
		/* 436760 */ void ClearMaskPointer();
		// !DECL 0x00436760 END
		// !DECL 0x004368d0 BEGIN
		/* 4368D0 */ void BlitDispatch(const RECT* destination, Raster* source, const RECT* sourceBounds, const uint* options);
		// !DECL 0x004368d0 END
		// !DECL 0x00436d50 BEGIN
		/* 436D50 */ void FreeBuffers();
		// !DECL 0x00436d50 END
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

	struct RasterRef {
		Raster* image;

		RasterRef() : image(0) {}
		~RasterRef() { if (image) image->Release(); }
		Raster* operator->() const { return image; }

	private:
		RasterRef(const RasterRef&);
		RasterRef& operator=(const RasterRef&);
	};

	struct StreamHost {
		const void* vtable;

		// !DECL 0x00436c60 BEGIN
		/* 436C60 */ void CDSImage_Save(IDSStream* stream);
		// !DECL 0x00436c60 END
		// !DECL 0x00437160 BEGIN
		/* 437160 */ void CDSImage_Load(IDSStream* stream);
		// !DECL 0x00437160 END
	};

	const void* vtable;
	Raster raster;
	const void* referencedVtable;
	int refs;
	StreamHost streamHost;
	const void* resourceVtable;
	void* chain;

	// !DECL 0x00425580 BEGIN
	/* 425580 */ CDSImage* CDSImage_InitDefaults() throw();
	// !DECL 0x00425580 END
	// !DECL 0x004255e0 BEGIN
	/* 4255E0 */ uchar* CDSImage_GetTypeInfo();
	// !DECL 0x004255e0 END
	// !DECL 0x004255f0 BEGIN
	/* 4255F0 */ uchar* CDSImage_GetTypeInfo_IDSReferenced();
	// !DECL 0x004255f0 END
	// !DECL 0x00425600 BEGIN
	/* 425600 */ uchar CDSImage_AdjustThisOffset(int param_1);
	// !DECL 0x00425600 END
	// !DECL 0x00425610 BEGIN
	/* 425610 */ uchar CDSFont_ScalarDeletingDtor_thunk_Sub4_CDSImage(uchar param_1);
	// !DECL 0x00425610 END
	// !DECL 0x00431d90 BEGIN
	/* 431D90 */ uchar CDSChain_AdjustThisOffset_ThisMinus48(int param_1);
	// !DECL 0x00431d90 END
	// !DECL 0x00431dc0 BEGIN
	/* 431DC0 */ uchar CDSImage_ReleaseRefcount_thunk_Sub4(int param_1);
	// !DECL 0x00431dc0 END
	// !DECL 0x00431dd0 BEGIN
	/* 431DD0 */ uchar CDSImage_ReleaseRefThunk(int param_1);
	// !DECL 0x00431dd0 END
	// !DECL 0x004322d0 BEGIN
	/* 4322D0 */ uchar CDSChain_AdjustThisOffset_ThisMinus54(int param_1);
	// !DECL 0x004322d0 END
	// !DECL 0x004322f0 BEGIN
	/* 4322F0 */ void CDSImage_ReleaseRefcount();
	// !DECL 0x004322f0 END
	// !DECL 0x00432320 BEGIN
	/* 432320 */ uchar CDSImage_ReleaseRefcount_thunk_Sub58(int param_1);
	// !DECL 0x00432320 END
	// !DECL 0x00437520 BEGIN
	/* 437520 */ uchar CDSImage_ScalarDeletingDtorThunk(uchar param_1);
	// !DECL 0x00437520 END
	// !DECL 0x00437530 BEGIN
	/* 437530 */ uchar CDSImage_ScalarDeletingDtor_thunk_Sub58(uchar param_1);
	// !DECL 0x00437530 END
	// !DECL 0x00437540 BEGIN
	/* 437540 */ uchar CDSFont_ScalarDeletingDtor_thunk_Sub4c(uchar param_1);
	// !DECL 0x00437540 END
	// !DECL 0x00437550 BEGIN
	/* 437550 */ uchar CDSImage_ReleaseRefcount_thunk_Sub4c(int param_1);
	// !DECL 0x00437550 END
	// !DECL 0x004375c0 BEGIN
	/* 4375C0 */ void* CDSImage_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x004375c0 END

	// !DECL 0x00425460 BEGIN
	/* 425460 */ void* CDSImage_ctor(int* param_1, int param_2, char param_3);
	// !DECL 0x00425460 END
	// !DECL 0x004254f0 BEGIN
	/* 4254F0 */ void CDSImage_dtor(void* param_1);
	// !DECL 0x004254f0 END
};

STATIC_ASSERT(sizeof(CDSImage::Raster) == 0x48);
STATIC_ASSERT(sizeof(CDSImage::RasterRef) == 4);
STATIC_ASSERT(sizeof(CDSImage::Region) == 12);
STATIC_ASSERT(sizeof(CDSImage) == 0x60);

#endif
