#pragma once

#include "CDSImage.h"
#include <stdio.h>
#define XMD_H
#undef FAR
extern "C" {
#include <jpeglib.h>
}
#undef XMD_H

extern "C" void jinit_memory_mgr(j_common_ptr context);

class CDSJpegImage
    : public CDSObject,
      public IDSImage,
      public IDSReferenced,
      public IDSStreamable,
      public IDSResource {
    static CDSInterfaceLink imageLink;
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

    int quality;

public:
    enum { ClassId = 0x15 };
    static ClassRegEntry classInfo;
    enum { BufferSize = 4096, DefaultQuality = 75 };

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();

    struct JpegSource;
    struct JpegDestination;
    struct JpegMemory;
    struct PoolBlock;
    static void InitSource(j_decompress_ptr context);
    static void FinishSource(j_decompress_ptr context);
    static void InitDestination(j_compress_ptr context);
    static boolean FlushDestination(j_compress_ptr context);
    static void FinishDestination(j_compress_ptr context);
    static void BindDestination(j_compress_ptr context, IDSStream* stream);
    static void ErrorExit(j_common_ptr context);
    static void ResetErrors(j_common_ptr context);
    static jpeg_error_mgr* InitErrors(jpeg_error_mgr* errors);
    template<class T, class Control>
    static T** AccessArray(j_common_ptr context, Control* array, JDIMENSION startRow, JDIMENSION rowCount,
                           boolean writable);
    static void FreePool(j_common_ptr context, int pool);
    static void DestroyMemory(j_common_ptr context);
    static boolean FillSource(j_decompress_ptr context);
    static void SkipSource(j_decompress_ptr context, long count);
    static void BindSource(j_decompress_ptr context, IDSStream* stream, int size);
    static void* AllocatePool(j_common_ptr context, int pool, size_t bytes);
    static void* AllocateBuffer(j_common_ptr context, int pool, size_t bytes);
    static JSAMPARRAY AllocateSamples(j_common_ptr context, int pool, JDIMENSION width, JDIMENSION height);
    static JBLOCKARRAY AllocateBlocks(j_common_ptr context, int pool, JDIMENSION width, JDIMENSION height);
    static jvirt_sarray_ptr RequestSamples(j_common_ptr context, int pool, boolean clear, JDIMENSION width,
                                           JDIMENSION height, JDIMENSION maxAccess);
    static jvirt_barray_ptr RequestBlocks(j_common_ptr context, int pool, boolean clear, JDIMENSION width,
                                          JDIMENSION height, JDIMENSION maxAccess);
    static void RealizeArrays(j_common_ptr context);
    virtual void Deserialize(IDSStream* stream);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual bool RequiresSeparateStream();
    static void CompressFromImage(IDSStream* stream, IDSImage* image, int quality);
    virtual void Serialize(IDSStream* stream);
    static void* CreateObject();
    static void DecompressToImage(IDSStream* stream, int size, IDSImage* image);

    CDSJpegImage();
};
