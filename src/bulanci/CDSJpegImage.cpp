#define JPEG_INTERNAL_OPTIONS
#include "CDSJpegImage.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include <string.h>
#include "IDSStream.h"
#include <jerror.h>
#include "CDSSimpleException.h"

struct CDSJpegImage::PoolBlock {
    enum { Alignment = 8, DefaultSize = 32 * 1024 };

    PoolBlock* next;
    size_t available;
    size_t capacity;

    uchar* Allocate(size_t bytes) {
        uchar* result = reinterpret_cast<uchar*>(this) + capacity - available;
        available -= bytes;
        return result;
    }
};

template<class T, class Control>
struct VirtualArray {
    T** rows;
    JDIMENSION height;
    JDIMENSION width;
    boolean clear;
    Control* next;
};

struct jvirt_sarray_control : VirtualArray<JSAMPLE, jvirt_sarray_control> {};
struct jvirt_barray_control : VirtualArray<JBLOCK, jvirt_barray_control> {};

struct CDSJpegImage::JpegMemory : jpeg_memory_mgr {
    PoolBlock* pools[JPOOL_NUMPOOLS];
    jvirt_sarray_ptr sampleArrays;
    jvirt_barray_ptr blockArrays;
    size_t bytesUsed;
};

struct CDSJpegImage::JpegSource : jpeg_source_mgr {
    JOCTET* buffer;
    IDSStream* stream;
    longlong streamStart;
    int length;
    int bytesRead;
};

struct CDSJpegImage::JpegDestination : jpeg_destination_mgr {
    IDSStream* stream;
    JOCTET* buffer;
};

STATIC_ASSERT(sizeof(jpeg_error_mgr) == 0x3c);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegMemory) == 0x48);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegSource) == 0x38);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegDestination) == 0x1c);
STATIC_ASSERT(sizeof(jvirt_sarray_control) == 0x14);
STATIC_ASSERT(sizeof(JBLOCK) == 0x80);
STATIC_ASSERT(sizeof(jpeg_compress_struct) == 0x168);
STATIC_ASSERT(sizeof(jpeg_decompress_struct) == 0x1b0);

template<class T, class Codec>
static inline T* AllocateSmall(Codec* context, int pool, size_t count = 1) {
    return static_cast<T*>(context->mem->alloc_small(
        reinterpret_cast<j_common_ptr>(context), pool, count * sizeof(T)));
}

template<class T>
static inline T* AllocateItems(j_common_ptr context, int pool, size_t count) {
    return static_cast<T*>(CDSJpegImage::AllocatePool(context, pool, count * sizeof(T)));
}

template<class Control>
static inline Control* RequestArray(j_common_ptr context, int pool, boolean clear,
                                    JDIMENSION width, JDIMENSION height) {
    Control* array = AllocateItems<Control>(context, pool, 1);
    array->rows = NULL;
    array->height = height;
    array->width = width;
    array->clear = clear;
    return array;
}

struct JpegScan {
    jpeg_error_mgr errors;
    JSAMPROW row;

    void SwapRedBlue(JDIMENSION width) const {
        JSAMPROW pixel = row;
        do {
            const JSAMPLE first = pixel[RGB_RED];
            pixel[RGB_RED] = pixel[RGB_BLUE];
            pixel[RGB_BLUE] = first;
            pixel += RGB_PIXELSIZE;
        } while (--width);
    }
};

#if defined(_MSC_VER) && defined(_M_IX86)
#define SWAP_JPEG_RED_BLUE(scan, width, loopLabel) \
    __asm {                                      \
        __asm mov esi, scan.row                  \
        __asm mov ecx, width                     \
        __asm loopLabel:                         \
        __asm mov al, [esi]                      \
        __asm mov ah, [esi + 2]                  \
        __asm mov [esi], ah                      \
        __asm mov [esi + 2], al                  \
        __asm add esi, 3                         \
        __asm dec ecx                            \
        __asm jnz loopLabel                      \
    }
#else
#define SWAP_JPEG_RED_BLUE(scan, width, loopLabel) scan.SwapRedBlue(width)
#endif

// !PROLOGUE END

// !FUNC 0x0047cbf0 BEGIN
ClassRegEntry jpegImageClass(CDSJpegImage::ClassId, &objectClass, CDSJpegImage::CreateObject);
// !FUNC 0x0047cbf0 END

// !FUNC 0x0047e810 BEGIN
// !FUNC 0x0047e810 END

// !FUNC 0x0047cc20 BEGIN
CDSInterfaceLink jpegImageInterface(&jpegImageClass, &imageInterfaceType,
    CastClassInterface<CDSJpegImage, IDSImage>);
// !FUNC 0x0047cc20 END

// !FUNC 0x0047e820 BEGIN
// !FUNC 0x0047e820 END

// !FUNC 0x0047cc50 BEGIN
CDSInterfaceLink jpegImageReferenced(&jpegImageClass, &referencedInterface,
    CastClassInterface<CDSJpegImage, IDSReferenced>);
// !FUNC 0x0047cc50 END

// !FUNC 0x0047e830 BEGIN
// !FUNC 0x0047e830 END

// !FUNC 0x0047cc80 BEGIN
CDSInterfaceLink jpegImageStreamable(&jpegImageClass, &streamableInterface,
    CastClassInterface<CDSJpegImage, IDSStreamable>);
// !FUNC 0x0047cc80 END

// !FUNC 0x0047e840 BEGIN
// !FUNC 0x0047e840 END

// !FUNC 0x0047ccb0 BEGIN
CDSInterfaceLink jpegImageResource(&jpegImageClass, &resourceInterface,
    CastClassInterface<CDSJpegImage, IDSResource>);
// !FUNC 0x0047ccb0 END

// !FUNC 0x0047e850 BEGIN
// !FUNC 0x0047e850 END

CDSObject* CDSJpegImage::GetOwner() {
    return this;
}

void CDSJpegImage::ReleaseObject() {
    ReleaseRef();
}

// !FUNC 0x00431440 BEGIN
void CDSJpegImage::InitSource(j_decompress_ptr context) {
    JpegSource* source = static_cast<JpegSource*>(context->src);
    source->stream->Seek(source->streamStart, IDSStream::SeekFromStart);
    source->bytesRead = 0;
}
// !FUNC 0x00431440 END

// !FUNC 0x00431470 BEGIN
void CDSJpegImage::FinishSource(j_decompress_ptr context) {
    static_cast<JpegSource*>(context->src)->stream = NULL;
}
// !FUNC 0x00431470 END

// !FUNC 0x00431480 BEGIN
void CDSJpegImage::InitDestination(j_compress_ptr context) {
    JpegDestination* dest = static_cast<JpegDestination*>(context->dest);
    dest->buffer = AllocateSmall<JOCTET>(context, JPOOL_IMAGE, BufferSize);
    dest->next_output_byte = dest->buffer;
    dest->free_in_buffer = BufferSize;
}
// !FUNC 0x00431480 END

// !FUNC 0x004314b0 BEGIN
boolean CDSJpegImage::FlushDestination(j_compress_ptr context) {
    JpegDestination* dest = static_cast<JpegDestination*>(context->dest);
    dest->stream->WriteBytes(dest->buffer, BufferSize);
    dest->next_output_byte = dest->buffer;
    dest->free_in_buffer = BufferSize;
    return TRUE;
}
// !FUNC 0x004314b0 END

// !FUNC 0x004314e0 BEGIN
void CDSJpegImage::FinishDestination(j_compress_ptr context) {
    JpegDestination* dest = static_cast<JpegDestination*>(context->dest);
    const size_t count = BufferSize - dest->free_in_buffer;
    if (count)
        dest->stream->WriteBytes(dest->buffer, count);
}
// !FUNC 0x004314e0 END

// !FUNC 0x00431510 BEGIN
void CDSJpegImage::BindDestination(j_compress_ptr context, IDSStream* stream) {
    if (!context->dest)
        context->dest = AllocateSmall<JpegDestination>(context, JPOOL_PERMANENT);
    JpegDestination* dest = static_cast<JpegDestination*>(context->dest);
    dest->init_destination = InitDestination;
    dest->empty_output_buffer = FlushDestination;
    dest->term_destination = FinishDestination;
    dest->stream = stream;
}
// !FUNC 0x00431510 END

// !FUNC 0x00431550 BEGIN
void CDSJpegImage::ErrorExit(j_common_ptr context) {
    jpeg_destroy(context);
    CDSSimpleException::CDSSimpleException_Throw(
        CDSSimpleException::CorruptJpeg, CDSSimpleException::DamagedJpeg);
}
// !FUNC 0x00431550 END

// !FUNC 0x00431570 BEGIN
void CDSJpegImage::ResetErrors(j_common_ptr context) {
    context->err->num_warnings = 0;
    context->err->msg_code = JMSG_NOMESSAGE;
}
// !FUNC 0x00431570 END

// !FUNC 0x00431590 BEGIN
jpeg_error_mgr* CDSJpegImage::InitErrors(jpeg_error_mgr* errors) {
    errors->error_exit = ErrorExit;
    errors->reset_error_mgr = ResetErrors;
    errors->trace_level = 0;
    errors->num_warnings = 0;
    errors->msg_code = JMSG_NOMESSAGE;
    errors->jpeg_message_table = NULL;
    errors->last_jpeg_message = 0;
    return errors;
}
// !FUNC 0x00431590 END

// !FUNC 0x004315c0 BEGIN
template<class T, class Control>
T** CDSJpegImage::AccessArray(j_common_ptr, Control* array, JDIMENSION startRow, JDIMENSION, boolean) {
    return array->rows + startRow;
}
// !FUNC 0x004315c0 END

// !FUNC 0x004315d0 BEGIN
void CDSJpegImage::FreePool(j_common_ptr context, int pool) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    PoolBlock* block = memory->pools[pool];
    while (block) {
        PoolBlock* next = block->next;
        memory->bytesUsed -= block->capacity - block->available - sizeof(PoolBlock);
        dsAllocator.Free(block);
        block = next;
    }
    memory->pools[pool] = NULL;
    if (pool == JPOOL_IMAGE) {
        memory->sampleArrays = NULL;
        memory->blockArrays = NULL;
    }
}
// !FUNC 0x004315d0 END

// !FUNC 0x00431630 BEGIN
void CDSJpegImage::DestroyMemory(j_common_ptr context) {
    for (int pool = JPOOL_PERMANENT; pool < JPOOL_NUMPOOLS; ++pool)
        FreePool(context, pool);
    dsAllocator.Free(context->mem);
    context->mem = NULL;
}
// !FUNC 0x00431630 END

// !FUNC 0x00431670 BEGIN
boolean CDSJpegImage::FillSource(j_decompress_ptr context) {
    JpegSource* source = static_cast<JpegSource*>(context->src);
    const int remaining = source->length - source->bytesRead;
    const int count = remaining > BufferSize ? BufferSize : remaining;
    if (count) {
        source->stream->ReadBytes(source->buffer, count);
        source->bytesRead += count;
        source->next_input_byte = source->buffer;
    }
    source->bytes_in_buffer = count;
    return TRUE;
}
// !FUNC 0x00431670 END

// !FUNC 0x004316c0 BEGIN
void CDSJpegImage::SkipSource(j_decompress_ptr context, long count) {
    JpegSource* source = static_cast<JpegSource*>(context->src);
    if (count > 0) {
        while (count > static_cast<long>(source->bytes_in_buffer)) {
            count -= source->bytes_in_buffer;
            FillSource(context);
        }
        source->next_input_byte += count;
        source->bytes_in_buffer -= count;
    }
}
// !FUNC 0x004316c0 END

// !FUNC 0x00431700 BEGIN
void CDSJpegImage::BindSource(j_decompress_ptr context, IDSStream* stream, int size) {
    if (!context->src) {
        JpegSource* source = AllocateSmall<JpegSource>(context, JPOOL_PERMANENT);
        context->src = source;
        source->buffer = AllocateSmall<JOCTET>(context, JPOOL_PERMANENT, BufferSize);
    }
    JpegSource* source = static_cast<JpegSource*>(context->src);
    source->init_source = InitSource;
    source->fill_input_buffer = FillSource;
    source->skip_input_data = SkipSource;
    source->resync_to_restart = jpeg_resync_to_restart;
    source->term_source = FinishSource;
    source->stream = stream;
    source->streamStart = stream->TellPosition();
    source->length = size;
    source->bytes_in_buffer = 0;
    source->next_input_byte = NULL;
}
// !FUNC 0x00431700 END

// !FUNC 0x00431790 BEGIN
void* CDSJpegImage::AllocatePool(j_common_ptr context, int pool, size_t bytes) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    PoolBlock* block = memory->pools[pool];
    bytes = (bytes + PoolBlock::Alignment - 1) & ~(PoolBlock::Alignment - 1);
    if (!block || block->available < bytes) {
        size_t size = PoolBlock::DefaultSize;
        if (bytes + sizeof(PoolBlock) >= size)
            size = bytes + sizeof(PoolBlock);
        PoolBlock* next;
        try {
            next = static_cast<PoolBlock*>(dsAllocator.Allocate(size));
            next->capacity = size;
            next->available = size - sizeof(PoolBlock);
            next->next = block;
        } catch (CDSException* error) {
            error->ReleaseObject();
            ERREXIT1(context, JERR_OUT_OF_MEMORY, 0);
        }
        memory->pools[pool] = block = next;
    }

    uchar* result = block->Allocate(bytes);
    memory->bytesUsed += bytes;
    return result;
}
// !FUNC 0x00431790 END

// !FUNC 0x00431880 BEGIN
void* CDSJpegImage::AllocateBuffer(j_common_ptr context, int pool, size_t bytes) {
    return AllocatePool(context, pool, bytes);
}
// !FUNC 0x00431880 END

// !FUNC 0x00431890 BEGIN
JSAMPARRAY CDSJpegImage::AllocateSamples(
    j_common_ptr context, int pool, JDIMENSION width, JDIMENSION height) {
    JSAMPARRAY rows = AllocateItems<JSAMPROW>(context, pool, height);
    JSAMPROW data = AllocateItems<JSAMPLE>(context, pool, width * height);
    for (JDIMENSION i = 0; i < height; ++i) {
        rows[i] = data;
        data += width;
    }
    return rows;
}
// !FUNC 0x00431890 END

// !FUNC 0x004318f0 BEGIN
JBLOCKARRAY CDSJpegImage::AllocateBlocks(
    j_common_ptr context, int pool, JDIMENSION width, JDIMENSION height) {
    JBLOCKARRAY rows = AllocateItems<JBLOCKROW>(context, pool, height);
    JBLOCKROW data = AllocateItems<JBLOCK>(context, pool, width * height);
    for (JDIMENSION i = 0; i < height; ++i) {
        rows[i] = data;
        data += width;
    }
    return rows;
}
// !FUNC 0x004318f0 END

// !FUNC 0x00431950 BEGIN
jvirt_sarray_ptr CDSJpegImage::RequestSamples(
    j_common_ptr context, int, boolean clear, JDIMENSION width, JDIMENSION height, JDIMENSION) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    jvirt_sarray_ptr array = RequestArray<jvirt_sarray_control>(context, JPOOL_IMAGE, clear, width, height);
    array->next = memory->sampleArrays;
    memory->sampleArrays = array;
    return array;
}
// !FUNC 0x00431950 END

// !FUNC 0x00431990 BEGIN
jvirt_barray_ptr CDSJpegImage::RequestBlocks(
    j_common_ptr context, int pool, boolean clear, JDIMENSION width, JDIMENSION height, JDIMENSION) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    jvirt_barray_ptr array = RequestArray<jvirt_barray_control>(context, pool, clear, width, height);
    array->next = memory->blockArrays;
    memory->blockArrays = array;
    return array;
}
// !FUNC 0x00431990 END

// !FUNC 0x004319d0 BEGIN
void CDSJpegImage::RealizeArrays(j_common_ptr context) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    for (jvirt_sarray_ptr array = memory->sampleArrays; array; array = array->next) {
        if (!array->rows) {
            array->rows = AllocateSamples(context, JPOOL_IMAGE, array->width, array->height);
            if (array->clear)
                memset(array->rows[0], 0, array->height * array->width * sizeof(JSAMPLE));
        }
    }
    for (jvirt_barray_ptr array = memory->blockArrays; array; array = array->next) {
        if (!array->rows) {
            array->rows = AllocateBlocks(context, JPOOL_IMAGE, array->width, array->height);
            if (array->clear)
                memset(array->rows[0], 0, array->height * array->width * sizeof(JBLOCK));
        }
    }
}
// !FUNC 0x004319d0 END

// !FUNC 0x00431a70 BEGIN
extern "C" void jinit_memory_mgr(j_common_ptr context) {
    context->mem = NULL;
    CDSJpegImage::JpegMemory* memory;
    try {
        memory = static_cast<CDSJpegImage::JpegMemory*>(dsAllocator.Allocate(sizeof(CDSJpegImage::JpegMemory)));
    } catch (CDSException* error) {
        error->ReleaseObject();
        ERREXIT1(context, JERR_OUT_OF_MEMORY, 0);
    }
    memory->alloc_small = CDSJpegImage::AllocateBuffer;
    memory->alloc_large = CDSJpegImage::AllocateBuffer;
    memory->alloc_sarray = CDSJpegImage::AllocateSamples;
    memory->alloc_barray = CDSJpegImage::AllocateBlocks;
    memory->request_virt_sarray = CDSJpegImage::RequestSamples;
    memory->request_virt_barray = CDSJpegImage::RequestBlocks;
    memory->realize_virt_arrays = CDSJpegImage::RealizeArrays;
    memory->access_virt_sarray = CDSJpegImage::AccessArray<JSAMPLE, jvirt_sarray_control>;
    memory->access_virt_barray = CDSJpegImage::AccessArray<JBLOCK, jvirt_barray_control>;
    memory->free_pool = CDSJpegImage::FreePool;
    memory->self_destruct = CDSJpegImage::DestroyMemory;
    memory->max_alloc_chunk = 0;
    memory->max_memory_to_use = 0;
    memory->bytesUsed = 0;
    memory->pools[JPOOL_PERMANENT] = NULL;
    memory->pools[JPOOL_IMAGE] = NULL;
    memory->sampleArrays = NULL;
    memory->blockArrays = NULL;
    context->mem = memory;
}
// !FUNC 0x00431a70 END

// !FUNC 0x00431b70 BEGIN
/* 431B70-431CBF 0014F */
void CDSJpegImage::DecompressToImage(IDSStream* stream, int size, IDSImage* image) {
    JpegScan scan;
    jpeg_decompress_struct context;
    try {
        context.err = InitErrors(&scan.errors);
        jpeg_create_decompress(&context);
        BindSource(&context, stream, size);
        jpeg_read_header(&context, TRUE);
        jpeg_start_decompress(&context);
        if (context.output_components != RGB_PIXELSIZE)
            CDSSimpleException::CDSSimpleException_Throw(
                CDSSimpleException::CorruptJpeg, CDSSimpleException::DamagedJpeg);
        image->CDSImage_Allocate(context.output_width, context.output_height,
                                 CDSRasterBlit::BGR24, false, DefaultColorCount);
        scan.row = static_cast<JSAMPROW>(image->GetColorPlane());
        while (context.output_scanline < context.output_height) {
            jpeg_read_scanlines(&context, &scan.row, 1);
            SWAP_JPEG_RED_BLUE(scan, context.output_width, decodeBGR);
            scan.row += image->stride;
        }
        jpeg_finish_decompress(&context);
        jpeg_destroy_decompress(&context);
    } catch (CDSException*) {
        jpeg_destroy_decompress(&context);
        throw;
    }
}
// !FUNC 0x00431b70 END

// !FUNC 0x00431cc0 BEGIN
void CDSJpegImage::Deserialize(IDSStream* stream) {
    DecompressToImage(stream, static_cast<int>(stream->GetSize()), this);
}
// !FUNC 0x00431cc0 END

// !FUNC 0x00431cf0 BEGIN
CDSJpegImage::CDSJpegImage() : quality(DefaultQuality) {}
// !FUNC 0x00431cf0 END

// !FUNC 0x00431d50 BEGIN
ClassRegEntry* CDSJpegImage::GetObjectClassTable() {
    return &jpegImageClass;
}
// !FUNC 0x00431d50 END

// !FUNC 0x00431d60 BEGIN
bool CDSJpegImage::DefaultResourceFlag() {
    return true;
}
// !FUNC 0x00431d60 END

// !FUNC 0x00431d70 BEGIN
// !FUNC 0x00431d70 END

// !FUNC 0x00431d80 BEGIN
// !FUNC 0x00431d80 END

// !FUNC 0x00431da0 BEGIN
// !FUNC 0x00431da0 END

// !FUNC 0x00431db0 BEGIN
// !FUNC 0x00431db0 END

// !FUNC 0x00431de0 BEGIN
// !FUNC 0x00431de0 END

// !FUNC 0x00431e50 BEGIN
/* 431E50-432027 001D7 */
void CDSJpegImage::CompressFromImage(IDSStream* stream, IDSImage* image, int quality) {
    const int format = image->format;
    if (format == CDSRasterBlit::BGR24) {
        JpegScan scan;
        jpeg_compress_struct context;
        try {
            context.err = InitErrors(&scan.errors);
            jpeg_create_compress(&context);
            BindDestination(&context, stream);
            context.image_width = image->dimensions.x;
            context.image_height = image->dimensions.y;
            context.input_components = RGB_PIXELSIZE;
            context.in_color_space = JCS_RGB;
            jpeg_set_defaults(&context);
            jpeg_set_quality(&context, quality, TRUE);
            context.write_JFIF_header = FALSE;
            jpeg_start_compress(&context, TRUE);
            scan.row = static_cast<JSAMPROW>(image->GetColorPlane());
            while (context.next_scanline < context.image_height) {
                SWAP_JPEG_RED_BLUE(scan, context.image_width, encodeRGB);
                jpeg_write_scanlines(&context, &scan.row, 1);
                SWAP_JPEG_RED_BLUE(scan, context.image_width, restoreBGR);
                scan.row += image->stride;
            }
            jpeg_finish_compress(&context);
            jpeg_destroy_compress(&context);
        } catch (CDSException*) {
            jpeg_destroy_compress(&context);
            throw;
        }
    } else {
        CDSImage converted(image->dimensions, CDSRasterBlit::BGR24, false);
        converted.BlitDispatch(NULL, image, NULL, NULL);
        CompressFromImage(stream, &converted, quality);
    }
}
// !FUNC 0x00431e50 END

#undef SWAP_JPEG_RED_BLUE

// !FUNC 0x00432030 BEGIN
void CDSJpegImage::Serialize(IDSStream* stream) {
    CompressFromImage(stream, this, quality);
}
// !FUNC 0x00432030 END

// !FUNC 0x00432070 BEGIN
void* CDSJpegImage::CreateObject() {
    return new CDSJpegImage;
}
// !FUNC 0x00432070 END

// !FUNC 0x00432090 BEGIN
// !FUNC 0x00432090 END
