#define JPEG_INTERNAL_OPTIONS
#include "CDSJpegImage.h"
#include "CDSAllocator.h"
#include <string.h>
#include "IDSStream.h"
#include <jerror.h>
#include "CDSSimpleException.h"

struct CDSJpegImage::PoolBlock {
    enum { AllocationUnit = 8, DefaultSize = 32 * 1024 };

    PoolBlock* next;
    size_t available;
    size_t capacity;

    size_t PayloadUsed() const { return capacity - available - sizeof(PoolBlock); }

    uchar* Allocate(size_t bytes) {
        uchar* result = reinterpret_cast<uchar*>(this + 1) + PayloadUsed();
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

    void Prepend(Control*& head) {
        next = head;
        head = static_cast<Control*>(this);
    }

    typedef T** (*Allocate)(j_common_ptr, int, JDIMENSION, JDIMENSION);

    void Realize(j_common_ptr context, Allocate allocate) {
        if (!rows) {
            rows = allocate(context, JPOOL_IMAGE, width, height);
            if (clear)
                memset(rows[0], 0, height * width * sizeof(T));
        }
    }
};

struct jvirt_sarray_control : VirtualArray<JSAMPLE, jvirt_sarray_control> {};
struct jvirt_barray_control : VirtualArray<JBLOCK, jvirt_barray_control> {};

struct CDSJpegImage::JpegMemory : jpeg_memory_mgr {
    PoolBlock* pools[JPOOL_NUMPOOLS];
    jvirt_sarray_ptr sampleArrays;
    jvirt_barray_ptr blockArrays;
    size_t bytesUsed;

    static JpegMemory* From(j_common_ptr context) { return static_cast<JpegMemory*>(context->mem); }
};

struct CDSJpegImage::JpegSource : jpeg_source_mgr {
    JOCTET* buffer;
    IDSStream* stream;
    LONGLONG streamStart;
    int length;
    int bytesRead;

    static JpegSource* From(j_decompress_ptr context) { return static_cast<JpegSource*>(context->src); }
};

struct CDSJpegImage::JpegDestination : jpeg_destination_mgr {
    IDSStream* stream;
    JOCTET* buffer;

    void ResetBuffer() {
        next_output_byte = buffer;
        free_in_buffer = BufferSize;
    }

    static JpegDestination* From(j_compress_ptr context) {
        return static_cast<JpegDestination*>(context->dest);
    }
};

C_ASSERT(sizeof(JSAMPLE) * RGB_PIXELSIZE == sizeof(RGBTRIPLE));
C_ASSERT(RGB_RED == 0 && RGB_GREEN == 1 && RGB_BLUE == 2);
C_ASSERT(sizeof(jpeg_error_mgr) == 0x3c);
C_ASSERT(sizeof(CDSJpegImage::JpegMemory) == 0x48);
C_ASSERT(sizeof(CDSJpegImage::JpegSource) == 0x38);
C_ASSERT(sizeof(CDSJpegImage::JpegDestination) == 0x1c);
C_ASSERT(sizeof(jvirt_sarray_control) == 0x14);
C_ASSERT(sizeof(JBLOCK) == 0x80);
C_ASSERT(sizeof(jpeg_compress_struct) == 0x168);
C_ASSERT(sizeof(jpeg_decompress_struct) == 0x1b0);

template<class T, class Codec>
static inline T* AllocateSmall(Codec* context, int pool, size_t count = 1) {
    return static_cast<T*>(
        context->mem->alloc_small(reinterpret_cast<j_common_ptr>(context), pool, count * sizeof(T)));
}

template<class T>
static inline T* AllocateItems(j_common_ptr context, int pool, size_t count) {
    return static_cast<T*>(CDSJpegImage::AllocatePool(context, pool, count * sizeof(T)));
}

template<class T>
static inline T** InitializeRows(T** rows, T* data, JDIMENSION width, JDIMENSION height) {
    for (JDIMENSION i = 0; i < height; ++i) {
        rows[i] = data;
        data += width;
    }
    return rows;
}

template<class Control>
static inline Control* RequestArray(j_common_ptr context, int pool, boolean clear, JDIMENSION width,
                                    JDIMENSION height) {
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
        __asm mov al, [esi + RGB_RED]            \
        __asm mov ah, [esi + RGB_BLUE]           \
        __asm mov [esi + RGB_RED], ah            \
        __asm mov [esi + RGB_BLUE], al           \
        __asm add esi, RGB_PIXELSIZE             \
        __asm dec ecx                            \
        __asm jnz loopLabel                      \
    }
#else
#define SWAP_JPEG_RED_BLUE(scan, width, loopLabel) scan.SwapRedBlue(width)
#endif

ClassRegEntry CDSJpegImage::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSJpegImage::imageLink(&classInfo, &IDSImage::interfaceInfo,
    CastClassInterface<CDSJpegImage, IDSImage>);

CDSInterfaceLink CDSJpegImage::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSJpegImage, IDSReferenced>);

CDSInterfaceLink CDSJpegImage::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSJpegImage, IDSStreamable>);

CDSInterfaceLink CDSJpegImage::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSJpegImage, IDSResource>);

CDSObject* CDSJpegImage::GetOwner() {
    return this;
}

void CDSJpegImage::ReleaseObject() {
    ReleaseRef();
}

void CDSJpegImage::InitSource(j_decompress_ptr context) {
    JpegSource* source = JpegSource::From(context);
    source->stream->Seek(source->streamStart, IDSStream::SeekFromStart);
    source->bytesRead = 0;
}

void CDSJpegImage::FinishSource(j_decompress_ptr context) {
    JpegSource::From(context)->stream = NULL;
}

void CDSJpegImage::InitDestination(j_compress_ptr context) {
    JpegDestination* dest = JpegDestination::From(context);
    dest->buffer = AllocateSmall<JOCTET>(context, JPOOL_IMAGE, BufferSize);
    dest->ResetBuffer();
}

boolean CDSJpegImage::FlushDestination(j_compress_ptr context) {
    JpegDestination* dest = JpegDestination::From(context);
    dest->stream->WriteBytes(dest->buffer, BufferSize);
    dest->ResetBuffer();
    return TRUE;
}

void CDSJpegImage::FinishDestination(j_compress_ptr context) {
    JpegDestination* dest = JpegDestination::From(context);
    const size_t count = BufferSize - dest->free_in_buffer;
    if (count)
        dest->stream->WriteBytes(dest->buffer, count);
}

void CDSJpegImage::BindDestination(j_compress_ptr context, IDSStream* stream) {
    if (!context->dest)
        context->dest = AllocateSmall<JpegDestination>(context, JPOOL_PERMANENT);
    JpegDestination* dest = JpegDestination::From(context);
    dest->init_destination = InitDestination;
    dest->empty_output_buffer = FlushDestination;
    dest->term_destination = FinishDestination;
    dest->stream = stream;
}

void CDSJpegImage::ErrorExit(j_common_ptr context) {
    jpeg_destroy(context);
    CDSSimpleException::Throw(CDSSimpleException::CorruptJpeg, GameText::InvalidJpeg);
}

void CDSJpegImage::ResetErrors(j_common_ptr context) {
    context->err->num_warnings = 0;
    context->err->msg_code = JMSG_NOMESSAGE;
}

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

template<class T, class Control>
T** CDSJpegImage::AccessArray(j_common_ptr, Control* array, JDIMENSION startRow, JDIMENSION, boolean) {
    return array->rows + startRow;
}

void CDSJpegImage::FreePool(j_common_ptr context, int pool) {
    JpegMemory* memory = JpegMemory::From(context);
    PoolBlock* block = memory->pools[pool];
    while (block) {
        PoolBlock* next = block->next;
        memory->bytesUsed -= block->PayloadUsed();
        dsAllocator.Free(block);
        block = next;
    }
    memory->pools[pool] = NULL;
    if (pool == JPOOL_IMAGE) {
        memory->sampleArrays = NULL;
        memory->blockArrays = NULL;
    }
}

void CDSJpegImage::DestroyMemory(j_common_ptr context) {
    for (int pool = JPOOL_PERMANENT; pool < JPOOL_NUMPOOLS; ++pool)
        FreePool(context, pool);
    dsAllocator.Free(context->mem);
    context->mem = NULL;
}

boolean CDSJpegImage::FillSource(j_decompress_ptr context) {
    JpegSource* source = JpegSource::From(context);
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

void CDSJpegImage::SkipSource(j_decompress_ptr context, long count) {
    JpegSource* source = JpegSource::From(context);
    if (count > 0) {
        while (count > static_cast<long>(source->bytes_in_buffer)) {
            count -= source->bytes_in_buffer;
            FillSource(context);
        }
        source->next_input_byte += count;
        source->bytes_in_buffer -= count;
    }
}

void CDSJpegImage::BindSource(j_decompress_ptr context, IDSStream* stream, int size) {
    if (!context->src) {
        JpegSource* source = AllocateSmall<JpegSource>(context, JPOOL_PERMANENT);
        context->src = source;
        source->buffer = AllocateSmall<JOCTET>(context, JPOOL_PERMANENT, BufferSize);
    }
    JpegSource* source = JpegSource::From(context);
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

void* CDSJpegImage::AllocatePool(j_common_ptr context, int pool, size_t bytes) {
    JpegMemory* memory = JpegMemory::From(context);
    PoolBlock* block = memory->pools[pool];
    bytes = (bytes + PoolBlock::AllocationUnit - 1) & ~(PoolBlock::AllocationUnit - 1);
    if (!block || block->available < bytes) {
        size_t size = PoolBlock::DefaultSize;
        const size_t required = bytes + sizeof(PoolBlock);
        if (required >= size)
            size = required;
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

void* CDSJpegImage::AllocateBuffer(j_common_ptr context, int pool, size_t bytes) {
    return AllocatePool(context, pool, bytes);
}

JSAMPARRAY CDSJpegImage::AllocateSamples(
    j_common_ptr context, int pool, JDIMENSION width, JDIMENSION height) {
    JSAMPARRAY rows = AllocateItems<JSAMPROW>(context, pool, height);
    JSAMPROW data = AllocateItems<JSAMPLE>(context, pool, width * height);
    return InitializeRows(rows, data, width, height);
}

JBLOCKARRAY CDSJpegImage::AllocateBlocks(
    j_common_ptr context, int pool, JDIMENSION width, JDIMENSION height) {
    JBLOCKARRAY rows = AllocateItems<JBLOCKROW>(context, pool, height);
    JBLOCKROW data = AllocateItems<JBLOCK>(context, pool, width * height);
    return InitializeRows(rows, data, width, height);
}

jvirt_sarray_ptr CDSJpegImage::RequestSamples(
    j_common_ptr context, int, boolean clear, JDIMENSION width, JDIMENSION height, JDIMENSION) {
    JpegMemory* memory = JpegMemory::From(context);
    jvirt_sarray_ptr array = RequestArray<jvirt_sarray_control>(context, JPOOL_IMAGE, clear, width, height);
    array->Prepend(memory->sampleArrays);
    return array;
}

jvirt_barray_ptr CDSJpegImage::RequestBlocks(
    j_common_ptr context, int pool, boolean clear, JDIMENSION width, JDIMENSION height, JDIMENSION) {
    JpegMemory* memory = JpegMemory::From(context);
    jvirt_barray_ptr array = RequestArray<jvirt_barray_control>(context, pool, clear, width, height);
    array->Prepend(memory->blockArrays);
    return array;
}

void CDSJpegImage::RealizeArrays(j_common_ptr context) {
    JpegMemory* memory = JpegMemory::From(context);
    for (jvirt_sarray_ptr array = memory->sampleArrays; array; array = array->next)
        array->Realize(context, AllocateSamples);
    for (jvirt_barray_ptr array = memory->blockArrays; array; array = array->next)
        array->Realize(context, AllocateBlocks);
}

extern "C" void jinit_memory_mgr(j_common_ptr context) {
    context->mem = NULL;
    CDSJpegImage::JpegMemory* memory;
    try {
        memory =
            static_cast<CDSJpegImage::JpegMemory*>(dsAllocator.Allocate(sizeof(CDSJpegImage::JpegMemory)));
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
    for (int pool = JPOOL_PERMANENT; pool < JPOOL_NUMPOOLS; ++pool)
        memory->pools[pool] = NULL;
    memory->sampleArrays = NULL;
    memory->blockArrays = NULL;
    context->mem = memory;
}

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
            CDSSimpleException::Throw(CDSSimpleException::CorruptJpeg, GameText::InvalidJpeg);
        image->Allocate(
            context.output_width, context.output_height, CDSRasterBlit::BGR24, false, DefaultColorCount);
        scan.row = image->GetColorPlane();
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

void CDSJpegImage::Deserialize(IDSStream* stream) {
    DecompressToImage(stream, static_cast<int>(stream->GetSize()), this);
}

CDSJpegImage::CDSJpegImage() : quality(DefaultQuality) {}

ClassRegEntry* CDSJpegImage::GetObjectClassTable() {
    return &classInfo;
}

bool CDSJpegImage::RequiresSeparateStream() {
    return true;
}

void CDSJpegImage::CompressFromImage(IDSStream* stream, IDSImage* image, int quality) {
    const CDSRasterBlit::Format format = image->format;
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
            scan.row = image->GetColorPlane();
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

#undef SWAP_JPEG_RED_BLUE

void CDSJpegImage::Serialize(IDSStream* stream) {
    CompressFromImage(stream, this, quality);
}

void* CDSJpegImage::CreateObject() {
    return new CDSJpegImage;
}
