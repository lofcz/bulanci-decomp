#include "CDSJpegImage.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include <string.h>
#include "IDSStream.h"
#include "CDSRasterBlit.h"
#include <jerror.h>
#include "CDSSimpleException.h"

// Stream callbacks for the embedded JPEG codec. The common context starts
// both compressor and decompressor records.
struct CDSJpegImage::PoolBlock {
    PoolBlock* next;
    uint available;
    uint capacity;
};

template<class T, class Control>
struct VirtualArray {
    T** rows;
    uint height;
    uint width;
    boolean clear;
    Control* next;
};

struct jvirt_sarray_control : VirtualArray<JSAMPLE, jvirt_sarray_control> {};
struct jvirt_barray_control : VirtualArray<JBLOCK, jvirt_barray_control> {};

struct CDSJpegImage::JpegMemory : jpeg_memory_mgr {
    PoolBlock* pools[JPOOL_NUMPOOLS];
    jvirt_sarray_control* sampleArrays;
    jvirt_barray_control* blockArrays;
    uint used;
};

struct CDSJpegImage::JpegSource : jpeg_source_mgr {
    uchar* buffer;
    IDSStream* stream;
    longlong start;
    int length;
    int consumed;
};

struct CDSJpegImage::JpegDestination : jpeg_destination_mgr {
    IDSStream* stream;
    uchar* buffer;
};

STATIC_ASSERT(sizeof(jpeg_error_mgr) == 0x3c);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegMemory) == 0x48);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegSource) == 0x38);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegDestination) == 0x1c);
STATIC_ASSERT(sizeof(jvirt_sarray_control) == 0x14);
STATIC_ASSERT(sizeof(JBLOCK) == 0x80);
STATIC_ASSERT(sizeof(jpeg_compress_struct) == 0x168);
STATIC_ASSERT(sizeof(jpeg_decompress_struct) == 0x1b0);

// IJG borrows both addresses for the scan. Both VC8 frames place the row
// immediately after the error manager, outside the converted image's storage.
struct JpegScan {
    jpeg_error_mgr errors;
    JSAMPROW row;

    void SwapRedBlue(JDIMENSION width) const {
        JSAMPROW pixel = row;
        do {
            JSAMPLE blue = pixel[0];
            pixel[0] = pixel[2];
            pixel[2] = blue;
            pixel += 3;
        } while (--width);
    }
};

// The x86 loops at 431C57, 431F41 and 431F69 use AL/AH to exchange BGR
// and RGB in place. Reload the row and width at each call site, leaving the
// scan cursor and row padding untouched. VC8 labels are function-scoped.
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
/* 47CBF0-47CC12 00022 */
ClassRegEntry jpegImageClass(0x15, &DAT_004b7bfc, CDSJpegImage::CreateObject);
// !FUNC 0x0047cbf0 END

// !FUNC 0x0047e810 BEGIN
/* 47E810-47E811 00001 */
// Compiler-generated exit callback for jpegImageClass.
// !FUNC 0x0047e810 END

// !FUNC 0x0047cc20 BEGIN
/* 47CC20-47CC45 00025 */
CDSInterfaceLink jpegImageInterface(&jpegImageClass, &DAT_004b8268,
    CastClassInterface<CDSJpegImage, IDSImage>);
// !FUNC 0x0047cc20 END

// !FUNC 0x0047e820 BEGIN
/* 47E820-47E821 00001 */
// Compiler-generated exit callback for jpegImageInterface.
// !FUNC 0x0047e820 END

// !FUNC 0x0047cc50 BEGIN
/* 47CC50-47CC75 00025 */
CDSInterfaceLink jpegImageReferenced(&jpegImageClass, &DAT_004b7c20,
    CastClassInterface<CDSJpegImage, IDSReferenced>);
// !FUNC 0x0047cc50 END

// !FUNC 0x0047e830 BEGIN
/* 47E830-47E831 00001 */
// Compiler-generated exit callback for jpegImageReferenced.
// !FUNC 0x0047e830 END

// !FUNC 0x0047cc80 BEGIN
/* 47CC80-47CCA5 00025 */
CDSInterfaceLink jpegImageStreamable(&jpegImageClass, &DAT_004b7cd8,
    CastClassInterface<CDSJpegImage, IDSStreamable>);
// !FUNC 0x0047cc80 END

// !FUNC 0x0047e840 BEGIN
/* 47E840-47E841 00001 */
// Compiler-generated exit callback for jpegImageStreamable.
// !FUNC 0x0047e840 END

// !FUNC 0x0047ccb0 BEGIN
/* 47CCB0-47CCD5 00025 */
CDSInterfaceLink jpegImageResource(&jpegImageClass, &DAT_004b7f04,
    CastClassInterface<CDSJpegImage, IDSResource>);
// !FUNC 0x0047ccb0 END

// !FUNC 0x0047e850 BEGIN
/* 47E850-47E851 00001 */
// Compiler-generated exit callback for jpegImageResource.
// !FUNC 0x0047e850 END

CDSObject* CDSJpegImage::GetOwner() {
    return this;
}

void CDSJpegImage::ReleaseObject() {
    ReleaseRef();
}

// !FUNC 0x00431440 BEGIN
/* 431440-431465 00025 */
void CDSJpegImage::InitSource(j_decompress_ptr context) {
    JpegSource* source = static_cast<JpegSource*>(context->src);
    source->stream->Seek(source->start, 0);
    source->consumed = 0;
}
// !FUNC 0x00431440 END

// !FUNC 0x00431470 BEGIN
/* 431470-43147F 0000F */
void CDSJpegImage::FinishSource(j_decompress_ptr context) {
    static_cast<JpegSource*>(context->src)->stream = 0;
}
// !FUNC 0x00431470 END

// !FUNC 0x00431480 BEGIN
/* 431480-4314A8 00028 */
void CDSJpegImage::InitDestination(j_compress_ptr context) {
    JpegDestination* dest = static_cast<JpegDestination*>(context->dest);
    dest->buffer = static_cast<uchar*>(context->mem->alloc_small(reinterpret_cast<j_common_ptr>(context), JPOOL_IMAGE, BufferSize));
    dest->next_output_byte = dest->buffer;
    dest->free_in_buffer = BufferSize;
}
// !FUNC 0x00431480 END

// !FUNC 0x004314b0 BEGIN
/* 4314B0-4314DB 0002B */
boolean CDSJpegImage::FlushDestination(j_compress_ptr context) {
    JpegDestination* dest = static_cast<JpegDestination*>(context->dest);
    dest->stream->WriteBytes(dest->buffer, BufferSize);
    dest->next_output_byte = dest->buffer;
    dest->free_in_buffer = BufferSize;
    return true;
}
// !FUNC 0x004314b0 END

// !FUNC 0x004314e0 BEGIN
/* 4314E0-431503 00023 */
void CDSJpegImage::FinishDestination(j_compress_ptr context) {
    JpegDestination* dest = static_cast<JpegDestination*>(context->dest);
    uint count = BufferSize - dest->free_in_buffer;
    if (count)
        dest->stream->WriteBytes(dest->buffer, count);
}
// !FUNC 0x004314e0 END

// !FUNC 0x00431510 BEGIN
/* 431510-43154E 0003E */
void CDSJpegImage::BindDestination(j_compress_ptr context, IDSStream* stream) {
    if (!context->dest)
        context->dest = static_cast<JpegDestination*>(
            context->mem->alloc_small(reinterpret_cast<j_common_ptr>(context), JPOOL_PERMANENT, sizeof(JpegDestination)));
    JpegDestination* dest = static_cast<JpegDestination*>(context->dest);
    dest->init_destination = InitDestination;
    dest->empty_output_buffer = FlushDestination;
    dest->term_destination = FinishDestination;
    dest->stream = stream;
}
// !FUNC 0x00431510 END

// !FUNC 0x00431550 BEGIN
/* 431550-431567 00017 */
void CDSJpegImage::ErrorExit(j_common_ptr context) {
    jpeg_destroy(context);
    CDSSimpleException::CDSSimpleException_Throw(13, 15);
}
// !FUNC 0x00431550 END

// !FUNC 0x00431570 BEGIN
/* 431570-431581 00011 */
void CDSJpegImage::ResetErrors(j_common_ptr context) {
    context->err->num_warnings = 0;
    context->err->msg_code = 0;
}
// !FUNC 0x00431570 END

// !FUNC 0x00431590 BEGIN
/* 431590-4315B3 00023 */
jpeg_error_mgr* CDSJpegImage::InitErrors(jpeg_error_mgr* errors) {
    errors->error_exit = ErrorExit;
    errors->reset_error_mgr = ResetErrors;
    errors->trace_level = 0;
    errors->num_warnings = 0;
    errors->msg_code = 0;
    errors->jpeg_message_table = 0;
    errors->last_jpeg_message = 0;
    return errors;
}
// !FUNC 0x00431590 END

// !FUNC 0x004315c0 BEGIN
/* 4315C0-4315CE 0000E */
template<class T, class Control>
T** CDSJpegImage::AccessArray(j_common_ptr, Control* array, uint start, uint, boolean) {
    // The sample and block specializations share one COMDAT in the executable.
    return array->rows + start;
}
// !FUNC 0x004315c0 END

// !FUNC 0x004315d0 BEGIN
/* 4315D0-431624 00054 */
void CDSJpegImage::FreePool(j_common_ptr context, int pool) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    PoolBlock* block = memory->pools[pool];
    while (block) {
        PoolBlock* next = block->next;
        memory->used -= block->capacity - block->available - sizeof(PoolBlock);
        DAT_004b7c94.Free(block);
        block = next;
    }
    memory->pools[pool] = 0;
    if (pool == JPOOL_IMAGE) {
        memory->sampleArrays = 0;
        memory->blockArrays = 0;
    }
}
// !FUNC 0x004315d0 END

// !FUNC 0x00431630 BEGIN
/* 431630-431662 00032 */
void CDSJpegImage::DestroyMemory(j_common_ptr context) {
    for (int pool = JPOOL_PERMANENT; pool < JPOOL_NUMPOOLS; ++pool)
        FreePool(context, pool);
    DAT_004b7c94.Free(context->mem);
    context->mem = 0;
}
// !FUNC 0x00431630 END

// !FUNC 0x00431670 BEGIN
/* 431670-4316B2 00042 */
boolean CDSJpegImage::FillSource(j_decompress_ptr context) {
    JpegSource* source = static_cast<JpegSource*>(context->src);
    int remaining = source->length - source->consumed;
    int count = remaining > BufferSize ? BufferSize : remaining;
    if (count) {
        source->stream->ReadBytes(source->buffer, count);
        source->consumed += count;
        source->next_input_byte = source->buffer;
    }
    source->bytes_in_buffer = count;
    return true;
}
// !FUNC 0x00431670 END

// !FUNC 0x004316c0 BEGIN
/* 4316C0-4316F1 00031 */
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
/* 431700-431783 00083 */
void CDSJpegImage::BindSource(j_decompress_ptr context, IDSStream* stream, int size) {
    if (!context->src) {
        JpegSource* source = static_cast<JpegSource*>(
            context->mem->alloc_small(reinterpret_cast<j_common_ptr>(context), JPOOL_PERMANENT, sizeof(JpegSource)));
        context->src = source;
        source->buffer = static_cast<uchar*>(context->mem->alloc_small(reinterpret_cast<j_common_ptr>(context), JPOOL_PERMANENT, BufferSize));
    }
    JpegSource* source = static_cast<JpegSource*>(context->src);
    source->init_source = InitSource;
    source->fill_input_buffer = FillSource;
    source->skip_input_data = SkipSource;
    source->resync_to_restart = jpeg_resync_to_restart;
    source->term_source = FinishSource;
    source->stream = stream;
    source->start = stream->TellPosition();
    source->length = size;
    source->bytes_in_buffer = 0;
    source->next_input_byte = 0;
}
// !FUNC 0x00431700 END

// !FUNC 0x00431790 BEGIN
/* 431790-43187E 000EE */
void* CDSJpegImage::AllocatePool(j_common_ptr context, int pool, uint bytes) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    PoolBlock* block = memory->pools[pool];
    bytes = (bytes + 7) & ~7u;
    if (!block || block->available < bytes) {
        uint size = 0x8000;
        if (bytes + sizeof(PoolBlock) >= size)
            size = bytes + sizeof(PoolBlock);
        PoolBlock* next;
        try {
            next = static_cast<PoolBlock*>(DAT_004b7c94.Allocate(size));
            next->capacity = size;
            next->available = size - sizeof(PoolBlock);
            next->next = block;
        } catch (CDSException* error) {
            error->ReleaseObject();
            context->err->msg_code = JERR_OUT_OF_MEMORY;
            context->err->msg_parm.i[0] = 0;
            context->err->error_exit(context);
        }
        memory->pools[pool] = block = next;
    }

    uchar* result = reinterpret_cast<uchar*>(block) + block->capacity - block->available;
    block->available -= bytes;
    memory->used += bytes;
    return result;
}
// !FUNC 0x00431790 END

// !FUNC 0x00431880 BEGIN
/* 431880-431885 00005 */
void* CDSJpegImage::AllocateBuffer(j_common_ptr context, int pool, uint bytes) {
    return AllocatePool(context, pool, bytes);
}
// !FUNC 0x00431880 END

// !FUNC 0x00431890 BEGIN
/* 431890-4318E3 00053 */
uchar** CDSJpegImage::AllocateSamples(j_common_ptr context, int pool, uint width, uint height) {
    uchar** rows = static_cast<uchar**>(AllocatePool(context, pool, height * sizeof(uchar*)));
    uchar* data = static_cast<uchar*>(AllocatePool(context, pool, width * height));
    for (uint i = 0; i < height; ++i) {
        rows[i] = data;
        data += width;
    }
    return rows;
}
// !FUNC 0x00431890 END

// !FUNC 0x004318f0 BEGIN
/* 4318F0-431946 00056 */
JBLOCK** CDSJpegImage::AllocateBlocks(j_common_ptr context, int pool, uint width, uint height) {
    JBLOCK** rows = static_cast<JBLOCK**>(AllocatePool(context, pool, height * sizeof(JBLOCK*)));
    JBLOCK* data = static_cast<JBLOCK*>(AllocatePool(context, pool, width * height * sizeof(JBLOCK)));
    for (uint i = 0; i < height; ++i) {
        rows[i] = data;
        data += width;
    }
    return rows;
}
// !FUNC 0x004318f0 END

// !FUNC 0x00431950 BEGIN
/* 431950-43198B 0003B */
jvirt_sarray_control* CDSJpegImage::RequestSamples(
    j_common_ptr context, int, boolean clear, uint width, uint height, uint) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    jvirt_sarray_control* array = static_cast<jvirt_sarray_control*>(
        AllocatePool(context, JPOOL_IMAGE, sizeof(jvirt_sarray_control)));
    array->rows = 0;
    array->height = height;
    array->width = width;
    array->clear = clear;
    array->next = memory->sampleArrays;
    memory->sampleArrays = array;
    return array;
}
// !FUNC 0x00431950 END

// !FUNC 0x00431990 BEGIN
/* 431990-4319CE 0003E */
jvirt_barray_control* CDSJpegImage::RequestBlocks(
    j_common_ptr context, int pool, boolean clear, uint width, uint height, uint) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    jvirt_barray_control* array = static_cast<jvirt_barray_control*>(
        AllocatePool(context, pool, sizeof(jvirt_barray_control)));
    array->rows = 0;
    array->height = height;
    array->width = width;
    array->clear = clear;
    array->next = memory->blockArrays;
    memory->blockArrays = array;
    return array;
}
// !FUNC 0x00431990 END

// !FUNC 0x004319d0 BEGIN
/* 4319D0-431A67 00097 */
void CDSJpegImage::RealizeArrays(j_common_ptr context) {
    JpegMemory* memory = static_cast<JpegMemory*>(context->mem);
    for (jvirt_sarray_control* array = memory->sampleArrays; array; array = array->next) {
        if (!array->rows) {
            array->rows = AllocateSamples(context, JPOOL_IMAGE, array->width, array->height);
            if (array->clear)
                memset(array->rows[0], 0, array->height * array->width);
        }
    }
    for (jvirt_barray_control* array = memory->blockArrays; array; array = array->next) {
        if (!array->rows) {
            array->rows = AllocateBlocks(context, JPOOL_IMAGE, array->width, array->height);
            if (array->clear)
                memset(array->rows[0], 0, array->height * array->width * sizeof(JBLOCK));
        }
    }
}
// !FUNC 0x004319d0 END

// !FUNC 0x00431a70 BEGIN
/* 431A70-431B61 000F1 */
extern "C" void jinit_memory_mgr(j_common_ptr context) {
    context->mem = 0;
    CDSJpegImage::JpegMemory* memory;
    try {
        memory = static_cast<CDSJpegImage::JpegMemory*>(DAT_004b7c94.Allocate(sizeof(CDSJpegImage::JpegMemory)));
    } catch (CDSException* error) {
        error->ReleaseObject();
        context->err->msg_code = JERR_OUT_OF_MEMORY;
        context->err->msg_parm.i[0] = 0;
        context->err->error_exit(context);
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
    memory->used = 0;
    memory->pools[0] = 0;
    memory->pools[1] = 0;
    memory->sampleArrays = 0;
    memory->blockArrays = 0;
    context->mem = memory;
}
// !FUNC 0x00431a70 END

// !FUNC 0x00431b70 BEGIN
/* 431B70-431CBF 0014F, including the catch at 431CA9 and its terminal INT3 */
void CDSJpegImage::DecompressToImage(IDSStream* stream, int size, IDSImage* image) {
    JpegScan scan;
    jpeg_decompress_struct context;
    try {
        context.err = InitErrors(&scan.errors);
        jpeg_create_decompress(&context);
        BindSource(&context, stream, size);
        jpeg_read_header(&context, TRUE);
        jpeg_start_decompress(&context);
        if (context.output_components != 3)
            CDSSimpleException::CDSSimpleException_Throw(13, 15);
        image->CDSImage_Allocate(context.output_width, context.output_height,
                                 CDSRasterBlit::BGR24, 0, -1);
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
/* 431CC0-431CEB 0002B */
void CDSJpegImage::Deserialize(IDSStream* stream) {
    DecompressToImage(stream, static_cast<int>(stream->GetSize()), this);
}
// !FUNC 0x00431cc0 END

// !FUNC 0x00431cf0 BEGIN
/* 431CF0-431D50 00060 */
CDSJpegImage::CDSJpegImage() : quality(75) {}
// !FUNC 0x00431cf0 END

// !FUNC 0x00431d50 BEGIN
/* 431D50-431D56 00006 */
ClassRegEntry* CDSJpegImage::GetObjectClassTable() {
    return &jpegImageClass;
}
// !FUNC 0x00431d50 END

// !FUNC 0x00431d60 BEGIN
/* 431D60-431D63 00003 */
bool CDSJpegImage::DefaultResourceFlag() {
    return true;
}
// !FUNC 0x00431d60 END

// !FUNC 0x00431d70 BEGIN
/* 431D70-431D78 00008 */
// Generated by VC8 for the IDSImage destructor adjustment.
// !FUNC 0x00431d70 END

// !FUNC 0x00431d80 BEGIN
/* 431D80-431D88 00008 */
// Generated by VC8 for the IDSReferenced destructor adjustment.
// !FUNC 0x00431d80 END

// !FUNC 0x00431da0 BEGIN
/* 431DA0-431DA8 00008 */
// Generated by VC8 for the IDSStreamable destructor adjustment.
// !FUNC 0x00431da0 END

// !FUNC 0x00431db0 BEGIN
/* 431DB0-431DB8 00008 */
// Generated by VC8 for the IDSResource destructor adjustment.
// !FUNC 0x00431db0 END

// !FUNC 0x00431de0 BEGIN
/* 431DE0-431E4E 0006E */
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x00431de0 END

// !FUNC 0x00431e50 BEGIN
/* 431E50-432027 001D7, including the catch at 431F98 */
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
            context.input_components = 3;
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
        CDSImage converted(image->dimensions, CDSRasterBlit::BGR24, 0);
        converted.BlitDispatch(0, image, 0, 0);
        CompressFromImage(stream, &converted, quality);
    }
}
// !FUNC 0x00431e50 END

#undef SWAP_JPEG_RED_BLUE

// !FUNC 0x00432030 BEGIN
/* 432030-432066 00036 */
void CDSJpegImage::Serialize(IDSStream* stream) {
    CompressFromImage(stream, this, quality);
}
// !FUNC 0x00432030 END

// !FUNC 0x00432070 BEGIN
/* 432070-432088 00018 */
void* CDSJpegImage::CreateObject() {
    return new CDSJpegImage;
}
// !FUNC 0x00432070 END

// !FUNC 0x00432090 BEGIN
/* 432090-4320AE 0001E */
// Generated by VC8 for the scalar deleting destructor.
// !FUNC 0x00432090 END
