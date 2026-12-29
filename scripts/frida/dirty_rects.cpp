// The game retains ownership of its live rectangle buffers. Both paths use
// the same allocator so the original destructors can free native results.
#include "CDSAllocator.h"
#include "CDSSimpleException.h"

CDSAllocator DAT_004b7c94;

namespace {
    CDSAllocator* allocator;
    typedef void* (__thiscall *ReallocateBuffer)(CDSAllocator*, void*, size_t);
    typedef void (__cdecl *ThrowError)(uint, uint);
    ReallocateBuffer reallocateBuffer;
    ThrowError throwError;
}

extern "C" __declspec(dllexport) void Bind(CDSAllocator* owner, ReallocateBuffer resize, ThrowError error) {
    allocator = owner;
    reallocateBuffer = resize;
    throwError = error;
}

void* CDSAllocator::Reallocate(void* buffer, size_t size) {
    return reallocateBuffer(allocator, buffer, size);
}

void CDSSimpleException::CDSSimpleException_Throw(uint code, uint index) {
    throwError(code, index);
}
