// The game retains ownership of its live rectangle buffers. Both paths use
// the same allocator so the original destructors can free native results.
#include "CDSAllocator.h"
#include "CDSSimpleException.h"

CDSAllocator dsAllocator;

namespace {
    CDSAllocator* allocator;
    typedef void* (__thiscall *ReallocateBuffer)(CDSAllocator*, void*, size_t);
    typedef void (__cdecl *ThrowError)(CDSException::Error, GameText::Id);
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

void CDSSimpleException::Throw(Error code, GameText::Id index) {
    throwError(code, index);
}
