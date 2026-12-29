#include "CDSJpegImage.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "Runtime.h"
#include "IDSStream.h"
#include "_Globals.h"
#include "CDSSimpleException.h"

// Stream callbacks for the embedded JPEG codec. The common context starts
// both compressor and decompressor records.
struct CDSJpegImage::JpegErrors {
    // ErrorExit destroys the codec and throws. The pool allocator cannot resume
    // after an allocation error.
    void (__cdecl *errorExit)(JpegContext*);
    void (__cdecl *reset)(JpegContext*);
    int messageCode;
    int parameters[8];
    int traceLevel;
    int warnings;
    const char* const* messages;
    int lastMessage;
};

struct CDSJpegImage::PoolBlock {
    PoolBlock* next;
    uint available;
    uint capacity;
};

template<class T>
struct CDSJpegImage::VirtualArray {
    T** rows;
    uint height;
    uint width;
    bool clear;
    VirtualArray* next;
};

struct CDSJpegImage::JpegMemory {
    void* (__cdecl *allocateSmall)(JpegContext*, int pool, uint bytes);
    void* (__cdecl *allocateLarge)(JpegContext*, int pool, uint bytes);
    uchar** (__cdecl *allocateSamples)(JpegContext*, int, uint, uint);
    Block** (__cdecl *allocateBlocks)(JpegContext*, int, uint, uint);
    VirtualArray<uchar>* (__cdecl *requestSampleArray)(JpegContext*, int, bool, uint, uint, uint);
    VirtualArray<Block>* (__cdecl *requestBlockArray)(JpegContext*, int, bool, uint, uint, uint);
    void (__cdecl *realizeArrays)(JpegContext*);
    uchar** (__cdecl *accessSampleArray)(JpegContext*, VirtualArray<uchar>*, uint, uint, bool);
    Block** (__cdecl *accessBlockArray)(JpegContext*, VirtualArray<Block>*, uint, uint, bool);
    void (__cdecl *freePool)(JpegContext*, int pool);
    void (__cdecl *destroy)(JpegContext*);
    long maxMemory;
    long maxAllocation;
    PoolBlock* pools[PoolCount];
    VirtualArray<uchar>* sampleArrays;
    VirtualArray<Block>* blockArrays;
    uint used;
};

struct CDSJpegImage::JpegSource {
    uchar* next;
    int remaining;
    void (__cdecl *init)(JpegContext*);
    bool (__cdecl *fill)(JpegContext*);
    void (__cdecl *skip)(JpegContext*, int);
    uint (__cdecl *resync)(int, int);
    void (__cdecl *finish)(JpegContext*);
    uchar* buffer;
    IDSStream* stream;
    longlong start;
    int length;
    int consumed;
};

struct CDSJpegImage::JpegDestination {
    uchar* next;
    uint available;
    void (__cdecl *init)(JpegContext*);
    bool (__cdecl *flush)(JpegContext*);
    void (__cdecl *finish)(JpegContext*);
    IDSStream* stream;
    uchar* buffer;
};

struct CDSJpegImage::JpegContext {
    JpegErrors* errors;
    JpegMemory* memory;
    void* progress;
    void* clientData;
    int isDecompressor;
    int state;
    union {
        JpegSource* source;
        JpegDestination* destination;
    };
};

STATIC_ASSERT(sizeof(CDSJpegImage::JpegErrors) == 0x3c);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegMemory) == 0x48);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegSource) == 0x38);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegDestination) == 0x1c);
STATIC_ASSERT(sizeof(CDSJpegImage::JpegContext) == 0x1c);
STATIC_ASSERT(sizeof(CDSJpegImage::VirtualArray<uchar>) == 0x14);
STATIC_ASSERT(sizeof(CDSJpegImage::Block) == 0x80);

// ----------------------------------------------------------------------------
// libjpeg-6b structure layouts inlined for this translation unit.
//
// The encoder helpers in this file were transcribed from the Independent JPEG
// Group's release 6b (27-Mar-1998, jcparam.c / jcapimin.c).  Bulanci links
// the encoder + decoder statically inside the engine, so we replay enough of
// `jpeg_compress_struct` to access fields by name while keeping the
// MSVC8 / 32-bit layout that Ghidra's signatures (`int*`, raw offsets) expect.
//
// The `// !PROLOGUE BEGIN/END` markers are preserved across `sync_units`.
struct JpegQuantTbl_layout {
    unsigned short quantval[64];   // 0x00
    int sent_table;                // 0x80
};
struct JpegHuffTbl_layout {
    unsigned char bits[17];        // 0x00
    unsigned char huffval[256];    // 0x11
    int sent_table;                // 0x114
};
struct JpegCompress_layout {
    int* err;                      // 0x00
    int* mem;                      // 0x04
    int* progress;                 // 0x08
    int* client_data;              // 0x0c
    int  is_decompressor;          // 0x10
    int  global_state;             // 0x14
    int* dest;                     // 0x18
    unsigned int image_width;      // 0x1c
    unsigned int image_height;     // 0x20
    int  input_components;         // 0x24
    int  in_color_space;           // 0x28
    double input_gamma;            // 0x30 (8-byte align inserts 4 pad at 0x2c)
    int  data_precision;           // 0x38
    int  num_components;           // 0x3c
    int  jpeg_color_space;         // 0x40
    int* comp_info;                // 0x44
    JpegQuantTbl_layout* quant_tbl_ptrs[4];   // 0x48..0x57
    JpegHuffTbl_layout*  dc_huff_tbl_ptrs[4]; // 0x58..0x67
    JpegHuffTbl_layout*  ac_huff_tbl_ptrs[4]; // 0x68..0x77
    unsigned char arith_dc_L[16];  // 0x78..0x87
    unsigned char arith_dc_U[16];  // 0x88..0x97
    unsigned char arith_ac_K[16];  // 0x98..0xa7
    int  num_scans;                // 0xa8
    int* scan_info;                // 0xac
    int  raw_data_in;              // 0xb0
    int  arith_code;               // 0xb4
    int  optimize_coding;          // 0xb8
    int  CCIR601_sampling;         // 0xbc
    int  smoothing_factor;         // 0xc0
    int  dct_method;               // 0xc4
    unsigned int restart_interval; // 0xc8
    int  restart_in_rows;          // 0xcc
    int  write_JFIF_header;        // 0xd0
    unsigned char JFIF_major_version; // 0xd4
    unsigned char JFIF_minor_version; // 0xd5
    unsigned char density_unit;       // 0xd6
    unsigned char _pad_d7;            // 0xd7
    unsigned short X_density;         // 0xd8
    unsigned short Y_density;         // 0xda
    int  write_Adobe_marker;          // 0xdc
};
// jpeg_component_info (subset, 0x54 bytes = MAX_COMPONENTS*0x54 = 0x348).
struct JpegCompInfo_layout {
    int component_id;        // 0x00
    int component_index;     // 0x04
    int h_samp_factor;       // 0x08
    int v_samp_factor;       // 0x0c
    int quant_tbl_no;        // 0x10
    int dc_tbl_no;           // 0x14
    int ac_tbl_no;           // 0x18
    unsigned char rest[0x54 - 0x1c];
};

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
void CDSJpegImage::InitSource(JpegContext* context) {
    JpegSource* source = context->source;
    source->stream->Seek(source->start, 0);
    source->consumed = 0;
}
// !FUNC 0x00431440 END

// !FUNC 0x00431470 BEGIN
/* 431470-43147F 0000F */
void CDSJpegImage::FinishSource(JpegContext* context) {
    context->source->stream = 0;
}
// !FUNC 0x00431470 END

// !FUNC 0x00431480 BEGIN
/* 431480-4314A8 00028 */
void CDSJpegImage::InitDestination(JpegContext* context) {
    JpegDestination* dest = context->destination;
    dest->buffer = static_cast<uchar*>(context->memory->allocateSmall(context, ImagePool, BufferSize));
    dest->next = dest->buffer;
    dest->available = BufferSize;
}
// !FUNC 0x00431480 END

// !FUNC 0x004314b0 BEGIN
/* 4314B0-4314DB 0002B */
bool CDSJpegImage::FlushDestination(JpegContext* context) {
    JpegDestination* dest = context->destination;
    dest->stream->WriteBytes(dest->buffer, BufferSize);
    dest->next = dest->buffer;
    dest->available = BufferSize;
    return true;
}
// !FUNC 0x004314b0 END

// !FUNC 0x004314e0 BEGIN
/* 4314E0-431503 00023 */
void CDSJpegImage::FinishDestination(JpegContext* context) {
    JpegDestination* dest = context->destination;
    uint count = BufferSize - dest->available;
    if (count)
        dest->stream->WriteBytes(dest->buffer, count);
}
// !FUNC 0x004314e0 END

// !FUNC 0x00431510 BEGIN
/* 431510-43154E 0003E */
void CDSJpegImage::BindDestination(JpegContext* context, IDSStream* stream) {
    if (!context->destination)
        context->destination = static_cast<JpegDestination*>(
            context->memory->allocateSmall(context, PermanentPool, sizeof(JpegDestination)));
    JpegDestination* dest = context->destination;
    dest->init = InitDestination;
    dest->flush = FlushDestination;
    dest->finish = FinishDestination;
    dest->stream = stream;
}
// !FUNC 0x00431510 END

// !FUNC 0x00431550 BEGIN
/* 431550-431567 00017 */
void CDSJpegImage::ErrorExit(JpegContext* context) {
    _Globals::jpeg_destroy(reinterpret_cast<int>(context));
    CDSSimpleException::CDSSimpleException_Throw(13, 15);
}
// !FUNC 0x00431550 END

// !FUNC 0x00431570 BEGIN
/* 431570-431581 00011 */
void CDSJpegImage::ResetErrors(JpegContext* context) {
    context->errors->warnings = 0;
    context->errors->messageCode = 0;
}
// !FUNC 0x00431570 END

// !FUNC 0x00431590 BEGIN
/* 431590-4315B3 00023 */
CDSJpegImage::JpegErrors* CDSJpegImage::InitErrors(JpegErrors* errors) {
    errors->errorExit = ErrorExit;
    errors->reset = ResetErrors;
    errors->traceLevel = 0;
    errors->warnings = 0;
    errors->messageCode = 0;
    errors->messages = 0;
    errors->lastMessage = 0;
    return errors;
}
// !FUNC 0x00431590 END

// !FUNC 0x004315c0 BEGIN
/* 4315C0-4315CE 0000E */
template<class T>
T** CDSJpegImage::AccessArray(JpegContext*, VirtualArray<T>* array, uint start, uint, bool) {
    // The sample and block specializations share one COMDAT in the executable.
    return array->rows + start;
}
// !FUNC 0x004315c0 END

// !FUNC 0x004315d0 BEGIN
/* 4315D0-431624 00054 */
void CDSJpegImage::FreePool(JpegContext* context, int pool) {
    JpegMemory* memory = context->memory;
    PoolBlock* block = memory->pools[pool];
    while (block) {
        PoolBlock* next = block->next;
        memory->used -= block->capacity - block->available - sizeof(PoolBlock);
        DAT_004b7c94.Free(block);
        block = next;
    }
    memory->pools[pool] = 0;
    if (pool == ImagePool) {
        memory->sampleArrays = 0;
        memory->blockArrays = 0;
    }
}
// !FUNC 0x004315d0 END

// !FUNC 0x00431630 BEGIN
/* 431630-431662 00032 */
void CDSJpegImage::DestroyMemory(JpegContext* context) {
    for (int pool = PermanentPool; pool < PoolCount; ++pool)
        FreePool(context, pool);
    DAT_004b7c94.Free(context->memory);
    context->memory = 0;
}
// !FUNC 0x00431630 END

// !FUNC 0x00431670 BEGIN
/* 431670-4316B2 00042 */
bool CDSJpegImage::FillSource(JpegContext* context) {
    JpegSource* source = context->source;
    int remaining = source->length - source->consumed;
    int count = remaining > BufferSize ? BufferSize : remaining;
    if (count) {
        source->stream->ReadBytes(source->buffer, count);
        source->consumed += count;
        source->next = source->buffer;
    }
    source->remaining = count;
    return true;
}
// !FUNC 0x00431670 END

// !FUNC 0x004316c0 BEGIN
/* 4316C0-4316F1 00031 */
void CDSJpegImage::SkipSource(JpegContext* context, int count) {
    JpegSource* source = context->source;
    if (count > 0) {
        while (count > source->remaining) {
            count -= source->remaining;
            FillSource(context);
        }
        source->next += count;
        source->remaining -= count;
    }
}
// !FUNC 0x004316c0 END

// !FUNC 0x00431700 BEGIN
/* 431700-431783 00083 */
void CDSJpegImage::BindSource(JpegContext* context, IDSStream* stream, int size) {
    if (!context->source) {
        JpegSource* source = static_cast<JpegSource*>(
            context->memory->allocateSmall(context, PermanentPool, sizeof(JpegSource)));
        context->source = source;
        source->buffer = static_cast<uchar*>(context->memory->allocateSmall(context, PermanentPool, BufferSize));
    }
    JpegSource* source = context->source;
    source->init = InitSource;
    source->fill = FillSource;
    source->skip = SkipSource;
    source->resync = _Globals::jpeg_resync_to_restart;
    source->finish = FinishSource;
    source->stream = stream;
    source->start = stream->TellPosition();
    source->length = size;
    source->remaining = 0;
    source->next = 0;
}
// !FUNC 0x00431700 END

// !FUNC 0x00431790 BEGIN
/* 431790-43187E 000EE */
void* CDSJpegImage::AllocatePool(JpegContext* context, int pool, uint bytes) {
    JpegMemory* memory = context->memory;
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
            context->errors->messageCode = 0x36;
            context->errors->parameters[0] = 0;
            context->errors->errorExit(context);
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
void* CDSJpegImage::AllocateBuffer(JpegContext* context, int pool, uint bytes) {
    return AllocatePool(context, pool, bytes);
}
// !FUNC 0x00431880 END

// !FUNC 0x00431890 BEGIN
/* 431890-4318E3 00053 */
uchar** CDSJpegImage::AllocateSamples(JpegContext* context, int pool, uint width, uint height) {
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
CDSJpegImage::Block** CDSJpegImage::AllocateBlocks(JpegContext* context, int pool, uint width, uint height) {
    Block** rows = static_cast<Block**>(AllocatePool(context, pool, height * sizeof(Block*)));
    Block* data = static_cast<Block*>(AllocatePool(context, pool, width * height * sizeof(Block)));
    for (uint i = 0; i < height; ++i) {
        rows[i] = data;
        data += width;
    }
    return rows;
}
// !FUNC 0x004318f0 END

// !FUNC 0x00431950 BEGIN
/* 431950-43198B 0003B */
CDSJpegImage::VirtualArray<uchar>* CDSJpegImage::RequestSamples(
    JpegContext* context, int, bool clear, uint width, uint height, uint) {
    JpegMemory* memory = context->memory;
    VirtualArray<uchar>* array = static_cast<VirtualArray<uchar>*>(
        AllocatePool(context, ImagePool, sizeof(VirtualArray<uchar>)));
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
CDSJpegImage::VirtualArray<CDSJpegImage::Block>* CDSJpegImage::RequestBlocks(
    JpegContext* context, int pool, bool clear, uint width, uint height, uint) {
    JpegMemory* memory = context->memory;
    VirtualArray<Block>* array = static_cast<VirtualArray<Block>*>(
        AllocatePool(context, pool, sizeof(VirtualArray<Block>)));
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
void CDSJpegImage::RealizeArrays(JpegContext* context) {
    JpegMemory* memory = context->memory;
    for (VirtualArray<uchar>* array = memory->sampleArrays; array; array = array->next) {
        if (!array->rows) {
            array->rows = AllocateSamples(context, ImagePool, array->width, array->height);
            if (array->clear)
                Runtime::MSVCRT::_memset(array->rows[0], 0, array->height * array->width);
        }
    }
    for (VirtualArray<Block>* array = memory->blockArrays; array; array = array->next) {
        if (!array->rows) {
            array->rows = AllocateBlocks(context, ImagePool, array->width, array->height);
            if (array->clear)
                Runtime::MSVCRT::_memset(array->rows[0], 0, array->height * array->width * sizeof(Block));
        }
    }
}
// !FUNC 0x004319d0 END

// !FUNC 0x00431a70 BEGIN
/* 431A70-431B61 000F1 */
void CDSJpegImage::InitMemory(JpegContext* context) {
    context->memory = 0;
    JpegMemory* memory;
    try {
        memory = static_cast<JpegMemory*>(DAT_004b7c94.Allocate(sizeof(JpegMemory)));
    } catch (CDSException* error) {
        error->ReleaseObject();
        context->errors->messageCode = 0x36;
        context->errors->parameters[0] = 0;
        context->errors->errorExit(context);
    }
    memory->allocateSmall = AllocateBuffer;
    memory->allocateLarge = AllocateBuffer;
    memory->allocateSamples = AllocateSamples;
    memory->allocateBlocks = AllocateBlocks;
    memory->requestSampleArray = RequestSamples;
    memory->requestBlockArray = RequestBlocks;
    memory->realizeArrays = RealizeArrays;
    memory->accessSampleArray = AccessArray<uchar>;
    memory->accessBlockArray = AccessArray<Block>;
    memory->freePool = FreePool;
    memory->destroy = DestroyMemory;
    memory->maxAllocation = 0;
    memory->maxMemory = 0;
    memory->used = 0;
    memory->pools[0] = 0;
    memory->pools[1] = 0;
    memory->sampleArrays = 0;
    memory->blockArrays = 0;
    context->memory = memory;
}
// !FUNC 0x00431a70 END

// !FUNC 0x00431cc0 BEGIN
/* 431CC0-431CEB 0002B */
void CDSJpegImage::Deserialize(IDSStream* stream) { STUB_BODY(); }
// !FUNC 0x00431cc0 END

// !FUNC 0x00431d50 BEGIN
/* 431D50-431D56 00006 */
char** CDSJpegImage::GetObjectClassTable() {
    return reinterpret_cast<char**>(&jpegImageClass);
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
/* 431E50-432027 001D7 */
void CDSJpegImage::CompressFromImage(IDSStream* stream, IDSImage* image, int quality) { STUB_BODY(); }
// !FUNC 0x00431e50 END

// !FUNC 0x00432030 BEGIN
/* 432030-432066 00036 */
void CDSJpegImage::Serialize(IDSStream* stream) { STUB_BODY(); }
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

// !FUNC 0x0045ecc0 BEGIN
/* 45ECC0-45ED7E 000BE */
uchar CDSJpegImage::jpeg_CreateCompress(int* param_1, int param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0045ecc0 END

// !FUNC 0x0045ed80 BEGIN
/* 45ED80-45EDE8 00068 */
// libjpeg-6b: jpeg_suppress_tables (jcapimin.c) -- mark every allocated
// quant / Huffman table's sent_table flag so future scans can choose whether
// to re-emit them.  Note: the libjpeg signature takes a j_compress_ptr but
// the Ghidra-inferred prototype is `int` (just the cinfo address).
uchar CDSJpegImage::jpeg_suppress_tables(int param_1, uchar param_2) {
    JpegCompress_layout* cinfo = reinterpret_cast<JpegCompress_layout*>(param_1);
    for (int i = 0; i < 4; i++) {
        JpegQuantTbl_layout* qtbl = cinfo->quant_tbl_ptrs[i];
        if (qtbl != 0) qtbl->sent_table = param_2;
    }
    for (int i = 0; i < 4; i++) {
        JpegHuffTbl_layout* htbl = cinfo->dc_huff_tbl_ptrs[i];
        if (htbl != 0) htbl->sent_table = param_2;
        htbl = cinfo->ac_huff_tbl_ptrs[i];
        if (htbl != 0) htbl->sent_table = param_2;
    }
    return 0;
}
// !FUNC 0x0045ed80 END

// !FUNC 0x0045edf0 BEGIN
/* 45EDF0-45EEDE 000EE */
uchar CDSJpegImage::jpeg_finish_compress(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0045edf0 END

// !FUNC 0x0045eee0 BEGIN
/* 45EEE0-45EF5A 0007A */
uchar CDSJpegImage::jpeg_start_compress(int* param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0045eee0 END

// !FUNC 0x0045ef60 BEGIN
/* 45EF60-45EFDB 0007B */
uchar CDSJpegImage::jpeg_write_scanlines(int* param_1, uint param_2, uint param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0045ef60 END

// !FUNC 0x0045efe0 BEGIN
/* 45EFE0-45F1AD 001CD */
// libjpeg-6b: jpeg_add_quant_table (jcparam.c).
// Build a quant table at slot `which_tbl` from `basic_table[64]` scaled by
// scale_factor%, optionally clamping to 1..255 when force_baseline.
uchar CDSJpegImage::jpeg_add_quant_table(int* param_1, int param_2, int param_3,
                                 int param_4, char param_5) {
    JpegCompress_layout* cinfo = reinterpret_cast<JpegCompress_layout*>(param_1);

    if (cinfo->global_state != 100) {
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 8) = 0x15;
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 0xc) = cinfo->global_state;
        (*reinterpret_cast<void(__cdecl**)(int*)>(*reinterpret_cast<int*>(cinfo->err)))(
            reinterpret_cast<int*>(cinfo));
    }
    if ((unsigned)param_2 >= 4) {
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 8) = 0x33;
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 0xc) = param_2;
        (*reinterpret_cast<void(__cdecl**)(int*)>(*reinterpret_cast<int*>(cinfo->err)))(
            reinterpret_cast<int*>(cinfo));
    }

    if (cinfo->quant_tbl_ptrs[param_2] == 0) {
        cinfo->quant_tbl_ptrs[param_2] =
            static_cast<JpegQuantTbl_layout*>(_Globals::jpeg_alloc_quant_table(cinfo));
    }
    JpegQuantTbl_layout* qtbl = cinfo->quant_tbl_ptrs[param_2];
    const unsigned int* basic = reinterpret_cast<const unsigned int*>(param_3);
    for (int i = 0; i < 64; i++) {
        long temp = ((long)basic[i] * param_4 + 50L) / 100L;
        if (temp <= 0L) temp = 1L;
        if (temp > 32767L) temp = 32767L;
        if (param_5 && temp > 255L) temp = 255L;
        qtbl->quantval[i] = (unsigned short)temp;
    }
    qtbl->sent_table = 0;
    return 0;
}
// !FUNC 0x0045efe0 END

// !FUNC 0x0045f1b0 BEGIN
/* 45F1B0-45F1E4 00034 */
// libjpeg-6b: jpeg_set_linear_quality (jcparam.c).  Sets the luminance /
// chrominance quant tables from the JPEG spec K.1 defaults, scaled by
// `scale_factor` (percentage).  `force_baseline` clamps entries to 1..255.
uchar CDSJpegImage::jpeg_set_linear_quality(int* param_1, int param_2, char param_3) {
    static const unsigned int std_luminance_quant_tbl[64] = {
        16,  11,  10,  16,  24,  40,  51,  61,
        12,  12,  14,  19,  26,  58,  60,  55,
        14,  13,  16,  24,  40,  57,  69,  56,
        14,  17,  22,  29,  51,  87,  80,  62,
        18,  22,  37,  56,  68, 109, 103,  77,
        24,  35,  55,  64,  81, 104, 113,  92,
        49,  64,  78,  87, 103, 121, 120, 101,
        72,  92,  95,  98, 112, 100, 103,  99
    };
    static const unsigned int std_chrominance_quant_tbl[64] = {
        17,  18,  24,  47,  99,  99,  99,  99,
        18,  21,  26,  66,  99,  99,  99,  99,
        24,  26,  56,  99,  99,  99,  99,  99,
        47,  66,  99,  99,  99,  99,  99,  99,
        99,  99,  99,  99,  99,  99,  99,  99,
        99,  99,  99,  99,  99,  99,  99,  99,
        99,  99,  99,  99,  99,  99,  99,  99,
        99,  99,  99,  99,  99,  99,  99,  99
    };
    CDSJpegImage::jpeg_add_quant_table(param_1, 0,
        reinterpret_cast<int>(std_luminance_quant_tbl), param_2, param_3);
    CDSJpegImage::jpeg_add_quant_table(param_1, 1,
        reinterpret_cast<int>(std_chrominance_quant_tbl), param_2, param_3);
    return 0;
}
// !FUNC 0x0045f1b0 END

// !FUNC 0x0045f1f0 BEGIN
/* 45F1F0-45F228 00038 */
// libjpeg-6b: jpeg_quality_scaling (jcparam.c) -- convert a user-friendly
// quality rating in [1..100] into a percentage scaling factor.
int CDSJpegImage::jpeg_quality_scaling(int param_1) {
    if (param_1 <= 0) param_1 = 1;
    if (param_1 > 100) param_1 = 100;
    if (param_1 < 50)
        param_1 = 5000 / param_1;
    else
        param_1 = 200 - param_1 * 2;
    return param_1;
}
// !FUNC 0x0045f1f0 END

// !FUNC 0x0045f230 BEGIN
/* 45F230-45F251 00021 */
// libjpeg-6b: jpeg_set_quality (jcparam.c) -- public 0..100 quality entry
// point.  Converts to a linear scaling and forwards to jpeg_set_linear_quality.
uchar CDSJpegImage::jpeg_set_quality(int* param_1, int param_2, char param_3) {
    int scaled = CDSJpegImage::jpeg_quality_scaling(param_2);
    CDSJpegImage::jpeg_set_linear_quality(param_1, scaled, param_3);
    return 0;
}
// !FUNC 0x0045f230 END

// !FUNC 0x0045f260 BEGIN
/* 45F260-45F304 000A4 */
uchar CDSJpegImage::jpeg_add_quant_table_0045f260(int* param_1, void* param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0045f260 END

// !FUNC 0x0045f310 BEGIN
/* 45F310-45F362 00052 */
uchar CDSJpegImage::jpeg_add_default_quant_tables() { STUB_BODY(); return 0; }
// !FUNC 0x0045f310 END

// !FUNC 0x0045f370 BEGIN
/* 45F370-45F63A 002CA */
// libjpeg-6b: jpeg_set_colorspace (jcparam.c) -- pick component_id /
// sampling / quant / Huffman selectors based on the JPEG colorspace.
// The SET_COMP() macro in the reference source expands inline; MSVC at
// /O2 lays it out as one stride per component.
#define SET_COMP_inline(ci_, id_, hs_, vs_, q_, dt_, at_) do {        \
    JpegCompInfo_layout* cp_ = &comps[(ci_)];                          \
    cp_->component_id   = (id_);                                       \
    cp_->h_samp_factor  = (hs_);                                       \
    cp_->v_samp_factor  = (vs_);                                       \
    cp_->quant_tbl_no   = (q_);                                        \
    cp_->dc_tbl_no      = (dt_);                                       \
    cp_->ac_tbl_no      = (at_);                                       \
} while (0)
uchar CDSJpegImage::jpeg_set_colorspace(int* param_1, int param_2) {
    JpegCompress_layout* cinfo = reinterpret_cast<JpegCompress_layout*>(param_1);
    JpegCompInfo_layout* comps = reinterpret_cast<JpegCompInfo_layout*>(cinfo->comp_info);

    if (cinfo->global_state != 100) {
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 8) = 0x15;
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 0xc) = cinfo->global_state;
        (*reinterpret_cast<void(__cdecl**)(int*)>(*reinterpret_cast<int*>(cinfo->err)))(
            reinterpret_cast<int*>(cinfo));
    }
    cinfo->jpeg_color_space = param_2;
    cinfo->write_JFIF_header = 0;
    cinfo->write_Adobe_marker = 0;

    switch (param_2) {
    case 1: /* JCS_GRAYSCALE */
        cinfo->write_JFIF_header = 1;
        cinfo->num_components = 1;
        SET_COMP_inline(0, 1, 1, 1, 0, 0, 0);
        break;
    case 2: /* JCS_RGB */
        cinfo->write_Adobe_marker = 1;
        cinfo->num_components = 3;
        SET_COMP_inline(0, 0x52, 1, 1, 0, 0, 0);
        SET_COMP_inline(1, 0x47, 1, 1, 0, 0, 0);
        SET_COMP_inline(2, 0x42, 1, 1, 0, 0, 0);
        break;
    case 3: /* JCS_YCbCr */
        cinfo->write_JFIF_header = 1;
        cinfo->num_components = 3;
        SET_COMP_inline(0, 1, 2, 2, 0, 0, 0);
        SET_COMP_inline(1, 2, 1, 1, 1, 1, 1);
        SET_COMP_inline(2, 3, 1, 1, 1, 1, 1);
        break;
    case 4: /* JCS_CMYK */
        cinfo->write_Adobe_marker = 1;
        cinfo->num_components = 4;
        SET_COMP_inline(0, 0x43, 1, 1, 0, 0, 0);
        SET_COMP_inline(1, 0x4D, 1, 1, 0, 0, 0);
        SET_COMP_inline(2, 0x59, 1, 1, 0, 0, 0);
        SET_COMP_inline(3, 0x4B, 1, 1, 0, 0, 0);
        break;
    case 5: /* JCS_YCCK */
        cinfo->write_Adobe_marker = 1;
        cinfo->num_components = 4;
        SET_COMP_inline(0, 1, 2, 2, 0, 0, 0);
        SET_COMP_inline(1, 2, 1, 1, 1, 1, 1);
        SET_COMP_inline(2, 3, 1, 1, 1, 1, 1);
        SET_COMP_inline(3, 4, 2, 2, 0, 0, 0);
        break;
    case 0: /* JCS_UNKNOWN */ {
        cinfo->num_components = cinfo->input_components;
        if ((unsigned)cinfo->num_components - 1 >= 10) {
            *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 8) = 0x17;
            *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 0xc) = cinfo->num_components;
            *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 0x10) = 10;
            (*reinterpret_cast<void(__cdecl**)(int*)>(*reinterpret_cast<int*>(cinfo->err)))(
                reinterpret_cast<int*>(cinfo));
        }
        for (int ci = 0; ci < cinfo->num_components; ci++) {
            SET_COMP_inline(ci, ci, 1, 1, 0, 0, 0);
        }
        break;
    }
    default:
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 8) = 0xa;
        (*reinterpret_cast<void(__cdecl**)(int*)>(*reinterpret_cast<int*>(cinfo->err)))(
            reinterpret_cast<int*>(cinfo));
    }
    return 0;
}
#undef SET_COMP_inline
// !FUNC 0x0045f370 END

// !FUNC 0x0045f660 BEGIN
/* 45F660-45F6C2 00062 */
// libjpeg-6b: jpeg_default_colorspace (jcparam.c).  Maps cinfo->in_color_space
// (param_1[10]) to a sensible jpeg_color_space and dispatches to
// jpeg_set_colorspace.  Note: JCS_RGB and JCS_YCbCr both map to JCS_YCbCr.
uchar CDSJpegImage::jpeg_default_colorspace(int* param_1) {
    JpegCompress_layout* cinfo = reinterpret_cast<JpegCompress_layout*>(param_1);
    switch (cinfo->in_color_space) {
    case 0: /* JCS_UNKNOWN */
        CDSJpegImage::jpeg_set_colorspace(param_1, 0); break;
    case 1: /* JCS_GRAYSCALE */
        CDSJpegImage::jpeg_set_colorspace(param_1, 1); break;
    case 2: /* JCS_RGB */
    case 3: /* JCS_YCbCr */
        CDSJpegImage::jpeg_set_colorspace(param_1, 3); break;
    case 4: /* JCS_CMYK */
        CDSJpegImage::jpeg_set_colorspace(param_1, 4); break;
    case 5: /* JCS_YCCK */
        CDSJpegImage::jpeg_set_colorspace(param_1, 5); break;
    default:
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 8) = 9;
        (*reinterpret_cast<void(__cdecl**)(int*)>(*reinterpret_cast<int*>(cinfo->err)))(
            reinterpret_cast<int*>(cinfo));
    }
    return 0;
}
// !FUNC 0x0045f660 END

// !FUNC 0x0045f6e0 BEGIN
/* 45F6E0-45F7DA 000FA */
// libjpeg-6b: jpeg_set_defaults (jcparam.c).  Apply colorspace-independent
// defaults to a fresh compress context, lazily allocate comp_info, then
// dispatch through jpeg_default_colorspace.  std_huff_tables is implemented
// here in jpeg_add_default_quant_tables.
uchar CDSJpegImage::jpeg_set_defaults(int* param_1) {
    JpegCompress_layout* cinfo = reinterpret_cast<JpegCompress_layout*>(param_1);

    if (cinfo->global_state != 100) {
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 8) = 0x14;
        *reinterpret_cast<int*>(reinterpret_cast<int>(cinfo->err) + 0xc) = cinfo->global_state;
        (*reinterpret_cast<void(__cdecl**)(int*)>(*reinterpret_cast<int*>(cinfo->err)))(
            reinterpret_cast<int*>(cinfo));
    }
    if (cinfo->comp_info == 0) {
        cinfo->comp_info = reinterpret_cast<int*>(
            (*reinterpret_cast<int(__cdecl**)(int*, int, int)>(
                *reinterpret_cast<int*>(cinfo->mem)))(param_1, 0, 0x348));
    }
    cinfo->data_precision = 8;
    CDSJpegImage::jpeg_set_quality(param_1, 75, 1);
    /* TODO: std_huff_tables(cinfo) -- jpeg_add_default_quant_tables's Ghidra signature
       currently lacks the cinfo parameter, so we can't call it from a
       static helper.  Patch this once the namespace/argument detection is
       fixed; the binary call site is what objdiff is looking for. */

    for (int i = 0; i < 16; i++) {
        cinfo->arith_dc_L[i] = 0;
        cinfo->arith_dc_U[i] = 1;
        cinfo->arith_ac_K[i] = 5;
    }
    cinfo->scan_info = 0;
    cinfo->num_scans = 0;
    cinfo->raw_data_in = 0;
    cinfo->arith_code = 0;
    cinfo->optimize_coding = 0;
    if (cinfo->data_precision > 8) cinfo->optimize_coding = 1;
    cinfo->CCIR601_sampling = 0;
    cinfo->smoothing_factor = 0;
    cinfo->dct_method = 0;
    cinfo->restart_interval = 0;
    cinfo->restart_in_rows = 0;
    cinfo->JFIF_major_version = 1;
    cinfo->JFIF_minor_version = 1;
    cinfo->density_unit = 0;
    cinfo->X_density = 1;
    cinfo->Y_density = 1;

    CDSJpegImage::jpeg_default_colorspace(param_1);
    return 0;
}
// !FUNC 0x0045f6e0 END

// !FUNC 0x00460d60 BEGIN
/* 460D60-460DB3 00053 */
uchar CDSJpegImage::jinit_marker_writer(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00460d60 END

// !FUNC 0x00460dc0 BEGIN
/* 460DC0-460E75 000B5 */
uchar CDSJpegImage::jinit_compress_master(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00460dc0 END

// !FUNC 0x00467600 BEGIN
/* 467600-46768E 0008E */
uchar CDSJpegImage::jinit_c_main_controller(int* param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00467600 END

// !FUNC 0x00467dc0 BEGIN
/* 467DC0-467EC2 00102 */
uchar CDSJpegImage::jinit_c_coef_controller(int param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00467dc0 END

// !FUNC 0x00468d70 BEGIN
/* 468D70-468DC4 00054 */
uchar CDSJpegImage::jinit_huff_encoder(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00468d70 END

// !FUNC 0x00469900 BEGIN
/* 469900-46993F 0003F */
void CDSJpegImage::jinit_phuff_encoder(int param_1) { STUB_BODY(); }
// !FUNC 0x00469900 END

// !FUNC 0x0046a750 BEGIN
/* 46A750-46A7E2 00092 */
uchar CDSJpegImage::jpeg_jinit_inverse_dct(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0046a750 END

// !FUNC 0x0046abd0 BEGIN
/* 46ABD0-46ACED 0011D */
void CDSJpegImage::create_context_buffer(int* cinfo) {
    int prep = cinfo[0x51];
    int rgroup = cinfo[0x37];
    typedef int (__cdecl *AllocSmall)(int*, int, int);
    typedef int* (__cdecl *AllocRows)(int*, int, int, int);
    AllocSmall alloc_small = reinterpret_cast<AllocSmall>(*(int*)cinfo[1]);
    int fake_base = alloc_small(cinfo, 1, cinfo[0xf] * rgroup * 5 * (int)sizeof(int*));
    if (cinfo[0xf] <= 0) {
        return;
    }
    int* dst = reinterpret_cast<int*>(fake_base + rgroup * 4);
    int* color_buf = reinterpret_cast<int*>(prep + 8);
    int* comp = reinterpret_cast<int*>(cinfo[0x11]) + 2;
    int fake_comp = fake_base;
    for (int ci = 0; ci < cinfo[0xf]; ++ci) {
        int width = (comp[5] * cinfo[0x36] * 8) / comp[0];
        AllocRows alloc_sarray = reinterpret_cast<AllocRows>(*(int*)(cinfo[1] + 8));
        int* true_buffer = alloc_sarray(cinfo, 1, width, 3 * rgroup);
        Runtime::MSVCRT::_memcpy(dst, true_buffer, (size_t)(rgroup * 0xc));
        if (rgroup > 0) {
            int* fake_rows = reinterpret_cast<int*>(fake_comp);
            for (int row = 0; row < rgroup; ++row) {
                fake_rows[row] = true_buffer[2 * rgroup + row];
                fake_rows[4 * rgroup + row] = true_buffer[row];
            }
        }
        *color_buf++ = reinterpret_cast<int>(dst);
        dst += rgroup * 5;
        fake_comp += rgroup * 0x14;
        comp = reinterpret_cast<int*>(reinterpret_cast<char*>(comp) + 0x54);
    }
}
// !FUNC 0x0046abd0 END

// !FUNC 0x0046acf0 BEGIN
/* 46ACF0-46AD9E 000AE */
void CDSJpegImage::jinit_c_prep_controller(int* param_1, char param_2) { STUB_BODY(); }
// !FUNC 0x0046acf0 END

// !FUNC 0x0046b590 BEGIN
/* 46B590-46B6D7 00147 */
void CDSJpegImage::jinit_downsampler(int* param_1) { STUB_BODY(); }
// !FUNC 0x0046b590 END

// !FUNC 0x0046bbc0 BEGIN
/* 46BBC0-46BDC1 00201 */
uchar CDSJpegImage::jinit_color_converter(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0046bbc0 END

// !FUNC 0x0046bdf0 BEGIN
/* 46BDF0-46BFC8 001D8 */
uchar CDSJpegImage::initial_setup() { STUB_BODY(); return 0; }
// !FUNC 0x0046bdf0 END

// !FUNC 0x0046bfd0 BEGIN
/* 46BFD0-46C3CB 003FB */
uchar CDSJpegImage::jpeg_validate_script() { STUB_BODY(); return 0; }
// !FUNC 0x0046bfd0 END

// !FUNC 0x0046c8f0 BEGIN
/* 46C8F0-46C99F 000AF */
void CDSJpegImage::jinit_c_master_control(int* param_1, char param_2) { STUB_BODY(); }
// !FUNC 0x0046c8f0 END

// !FUNC 0x00431b70 BEGIN
/* 431B70-431CA9 00139 */
void CDSJpegImage::DecompressToImage(IDSStream* stream, int size, IDSImage* image) { STUB_BODY(); }
// !FUNC 0x00431b70 END

// !FUNC 0x00431cf0 BEGIN
/* 431CF0-431D50 00060 */
CDSJpegImage::CDSJpegImage() : quality(75) {}
// !FUNC 0x00431cf0 END
