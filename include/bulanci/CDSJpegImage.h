#ifndef _C_D_S_JPEG_IMAGE
#define _C_D_S_JPEG_IMAGE

#include "CDSImage.h"
#include <stdio.h>
extern "C" {
#include <jpeglib.h>
}

extern ClassRegEntry jpegImageClass;

// !DECL 0x00431a70 BEGIN
extern "C" void jinit_memory_mgr(j_common_ptr context);
// !DECL 0x00431a70 END

class CDSJpegImage : public CDSObject, public IDSImage, public IDSReferenced,
                     public IDSStreamable, public IDSResource {
    int quality;
public:
    enum { ClassId = 0x15 };
    enum { BufferSize = 4096, DefaultQuality = 75 };

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();

    struct JpegSource;
    struct JpegDestination;
    struct JpegMemory;
    struct PoolBlock;
    // !DECL 0x00431440 BEGIN
    static void InitSource(j_decompress_ptr context);
    // !DECL 0x00431440 END
    // !DECL 0x00431470 BEGIN
    static void FinishSource(j_decompress_ptr context);
    // !DECL 0x00431470 END
    // !DECL 0x00431480 BEGIN
    static void InitDestination(j_compress_ptr context);
    // !DECL 0x00431480 END
    // !DECL 0x004314b0 BEGIN
    static boolean FlushDestination(j_compress_ptr context);
    // !DECL 0x004314b0 END
    // !DECL 0x004314e0 BEGIN
    static void FinishDestination(j_compress_ptr context);
    // !DECL 0x004314e0 END
    // !DECL 0x00431510 BEGIN
    static void BindDestination(j_compress_ptr context, IDSStream* stream);
    // !DECL 0x00431510 END
    // !DECL 0x00431550 BEGIN
    static void ErrorExit(j_common_ptr context);
    // !DECL 0x00431550 END
    // !DECL 0x00431570 BEGIN
    static void ResetErrors(j_common_ptr context);
    // !DECL 0x00431570 END
    // !DECL 0x00431590 BEGIN
    static jpeg_error_mgr* InitErrors(jpeg_error_mgr* errors);
    // !DECL 0x00431590 END
    // !DECL 0x004315c0 BEGIN
    template<class T, class Control>
    static T** AccessArray(j_common_ptr context, Control* array,
                           JDIMENSION startRow, JDIMENSION rowCount, boolean writable);
    // !DECL 0x004315c0 END
    // !DECL 0x004315d0 BEGIN
    static void FreePool(j_common_ptr context, int pool);
    // !DECL 0x004315d0 END
    // !DECL 0x00431630 BEGIN
    static void DestroyMemory(j_common_ptr context);
    // !DECL 0x00431630 END
    // !DECL 0x00431670 BEGIN
    static boolean FillSource(j_decompress_ptr context);
    // !DECL 0x00431670 END
    // !DECL 0x004316c0 BEGIN
    static void SkipSource(j_decompress_ptr context, long count);
    // !DECL 0x004316c0 END
    // !DECL 0x00431700 BEGIN
    static void BindSource(j_decompress_ptr context, IDSStream* stream, int size);
    // !DECL 0x00431700 END
    // !DECL 0x00431790 BEGIN
    static void* AllocatePool(j_common_ptr context, int pool, size_t bytes);
    // !DECL 0x00431790 END
    // !DECL 0x00431880 BEGIN
    static void* AllocateBuffer(j_common_ptr context, int pool, size_t bytes);
    // !DECL 0x00431880 END
    // !DECL 0x00431890 BEGIN
    static JSAMPARRAY AllocateSamples(j_common_ptr context, int pool, JDIMENSION width, JDIMENSION height);
    // !DECL 0x00431890 END
    // !DECL 0x004318f0 BEGIN
    static JBLOCKARRAY AllocateBlocks(j_common_ptr context, int pool, JDIMENSION width, JDIMENSION height);
    // !DECL 0x004318f0 END
    // !DECL 0x00431950 BEGIN
    static jvirt_sarray_ptr RequestSamples(j_common_ptr context, int pool, boolean clear,
        JDIMENSION width, JDIMENSION height, JDIMENSION maxAccess);
    // !DECL 0x00431950 END
    // !DECL 0x00431990 BEGIN
    static jvirt_barray_ptr RequestBlocks(j_common_ptr context, int pool, boolean clear,
        JDIMENSION width, JDIMENSION height, JDIMENSION maxAccess);
    // !DECL 0x00431990 END
    // !DECL 0x004319d0 BEGIN
    static void RealizeArrays(j_common_ptr context);
    // !DECL 0x004319d0 END
    // !DECL 0x00431cc0 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00431cc0 END
    // !DECL 0x00431d50 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00431d50 END
    // !DECL 0x00431d60 BEGIN
    virtual bool DefaultResourceFlag();
    // !DECL 0x00431d60 END
    // !DECL 0x00431d70 BEGIN
    // !DECL 0x00431d70 END
    // !DECL 0x00431d80 BEGIN
    // !DECL 0x00431d80 END
    // !DECL 0x00431da0 BEGIN
    // !DECL 0x00431da0 END
    // !DECL 0x00431db0 BEGIN
    // !DECL 0x00431db0 END
    // !DECL 0x00431de0 BEGIN
    // !DECL 0x00431de0 END
    // !DECL 0x00431e50 BEGIN
    static void CompressFromImage(IDSStream* stream, IDSImage* image, int quality);
    // !DECL 0x00431e50 END
    // !DECL 0x00432030 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00432030 END
    // !DECL 0x00432070 BEGIN
    static void* CreateObject();
    // !DECL 0x00432070 END
    // !DECL 0x00432090 BEGIN
    // !DECL 0x00432090 END
    // !DECL 0x00431b70 BEGIN
    static void DecompressToImage(IDSStream* stream, int size, IDSImage* image);
    // !DECL 0x00431b70 END

    // !DECL 0x00431cf0 BEGIN
    CDSJpegImage();
    // !DECL 0x00431cf0 END
};

#endif
