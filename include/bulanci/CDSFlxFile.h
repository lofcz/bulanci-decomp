#ifndef _C_D_S_FLX_FILE
#define _C_D_S_FLX_FILE

#include "CDSImage.h"
#include "CDSHeapBuffer.h"
#include "IDSStream.h"

extern ClassRegEntry flxFileClass;

class __declspec(novtable) IDSVideoSource : public IDSInterface {
public:
    enum { InterfaceId = 14 };
    IDSImage::Point dimensions;
    int format;
    uint durationMs, frameCount;

    void SetTiming(uint milliseconds, uint count) {
        durationMs = milliseconds;
        frameCount = count;
    }

    uint FrameTime(uint index) const { return index * durationMs / frameCount; }

    // !DECL 0x00428da0 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00428da0 END
    virtual void CloseStream() = 0;
    virtual uint CreateCursor() = 0;
    virtual void ResetCursor(uint* cursor, IDSImage* image) = 0;
    virtual void DecodeFrame(uint* cursor, IDSImage* image) = 0;
    virtual void ReleaseCursor(uint cursor) = 0;
    virtual IDSImage* CreateBoundClone() = 0;
};

STATIC_ASSERT(sizeof(IDSVideoSource) == 0x18);

class CDSFlxFile : public CDSObject, public IDSVideoSource, public IDSReferenced,
                   public IDSStreamable, public IDSResource {
    longlong frameDataStart;
    CDSStreamRef stream;
    CDSHeapBuffer frameData;
    uint loopOffset, frameDataSize, maxFrameSize;
    int colorKey;

public:
    enum { ClassId = 0x34 };

    virtual CDSObject* GetOwner();
    virtual uint CreateCursor() { return 0; }
    virtual void ReleaseCursor(uint) {}
    virtual void Serialize(IDSStream*) {}

    // !DECL 0x00432ac0 BEGIN
    virtual void Deserialize(IDSStream* source);
    // !DECL 0x00432ac0 END
    // !DECL 0x00432b60 BEGIN
    virtual void CloseStream();
    // !DECL 0x00432b60 END
    // !DECL 0x00432740 BEGIN
    static void DecodeRleColor(size_t bytes, const uchar* source, void* destination);
    // !DECL 0x00432740 END
    // !DECL 0x00432780 BEGIN
    static void DecodeDeltaColor(size_t bytes, const uchar* source, void* destination);
    // !DECL 0x00432780 END
    // !DECL 0x004327e0 BEGIN
    static void DecodeCopyColor(size_t bytes, void* source, void* destination);
    // !DECL 0x004327e0 END
    // !DECL 0x00432800 BEGIN
    static void DecodePaletteRgb(size_t bytes, const uchar* source, void* destination);
    // !DECL 0x00432800 END
    // !DECL 0x00432840 BEGIN
    virtual void ResetCursor(uint* cursor, IDSImage* image);
    // !DECL 0x00432840 END
    // !DECL 0x00432850 BEGIN
    static void DecodeRegionList(size_t bytes, const uchar* source, CDSImage::Raster* image);
    // !DECL 0x00432850 END
    // !DECL 0x004328e0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004328e0 END
    // !DECL 0x004328f0 BEGIN
    // !DECL 0x004328f0 END
    // !DECL 0x00432900 BEGIN
    // !DECL 0x00432900 END
    // !DECL 0x00432910 BEGIN
    // !DECL 0x00432910 END
    // !DECL 0x00432920 BEGIN
    // !DECL 0x00432920 END
    // !DECL 0x00432930 BEGIN
    // !DECL 0x00432930 END
    // !DECL 0x00432940 BEGIN
    // !DECL 0x00432940 END
    // !DECL 0x00432950 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00432950 END
    // !DECL 0x00432980 BEGIN
    // !DECL 0x00432980 END
    // !DECL 0x00432990 BEGIN
    // !DECL 0x00432990 END
    // !DECL 0x004329a0 BEGIN
    // !DECL 0x004329a0 END
    // !DECL 0x004329b0 BEGIN
    // !DECL 0x004329b0 END
    // !DECL 0x004329c0 BEGIN
    // !DECL 0x004329c0 END
    // !DECL 0x00432a50 BEGIN
    static void* CreateObject();
    // !DECL 0x00432a50 END
    // !DECL 0x00432aa0 BEGIN
    // !DECL 0x00432aa0 END
    // !DECL 0x00432be0 BEGIN
    virtual IDSImage* CreateBoundClone();
    // !DECL 0x00432be0 END
    // !DECL 0x00432c60 BEGIN
    virtual void DecodeFrame(uint* cursor, IDSImage* image);
    // !DECL 0x00432c60 END
};

STATIC_ASSERT(sizeof(CDSFlxFile) == 0x50);

#endif
