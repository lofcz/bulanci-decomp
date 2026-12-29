// Native half of script_vm.py. Use the matched CDSScript unit unmodified.
#include "CDSScript.h"
#include "CDSEasyMemStream.h"
#include "CDSFilterStream.h"
#include "CDSStreamStorage.h"
#include "CDSStrmResInfo.h"
#include "CDSResourceSign.h"
#include "CDSResourceException.h"
#include "CDSApiException.h"
#include "CDSSimpleException.h"
#include "CDSStreamException.h"
#include "Runtime.h"
#include "_Globals.h"
#include <malloc.h>
#include <string.h>

extern "C" int __cdecl printf(const char*, ...);
extern "C" int __cdecl rand();
extern "C" __declspec(noreturn) void __cdecl abort();

// Supply the allocator and data symbols normally provided by the game.
extern "C" {
    CDSAllocator DAT_004b7c94;
    uint (__stdcall *PTR_AtlGetThreadACPThunk_004afbfc)();
    uchar PTR_DAT_004ae414;
    uchar PTR_DAT_004afce0;
    uchar PTR_DAT_004afd18;
}

static int allocations;
void* CDSAllocator::Allocate(size_t bytes) {
    void* memory = malloc(bytes);
    if (!memory)
        abort();
    ++allocations;
    return memory;
}

void CDSAllocator::Free(void* memory) {
    if (memory)
        --allocations;
    free(memory);
}

void* CDSAllocator::Reallocate(void* memory, size_t bytes) {
    if (!bytes) {
        Free(memory);
        return 0;
    }
    if (!memory)
        return Allocate(bytes);
    void* resized = realloc(memory, bytes);
    if (!resized)
        abort();
    return resized;
}

int Runtime::MSVCRT::_rand() { return rand(); }

// Reaching an unrelated subsystem or throwing a stream error is a test
// failure. These definitions let the linker resolve the complete units.
int Runtime::MSVCRT::_vswprintf(wchar_t*, wchar_t*, int) { abort(); }
wchar_t* Runtime::MSVCRT::_wcslwr(wchar_t*) { abort(); }
wchar_t* Runtime::MSVCRT::_wcsncpy(wchar_t*, wchar_t*, size_t) { abort(); }
void* Runtime::MSVCRT::_calloc(size_t, size_t) { abort(); }
void* Runtime::MSVCRT::_recalloc(void*, size_t, size_t) { abort(); }
void CDSApiException::CDSApiException_ThrowFromGetLastError() { abort(); }
void CDSApiException::CDSApiException_ThrowFromWin32(uint) { abort(); }
void _Globals::RaiseStreamException(uint, IDSStream*) { abort(); }
void CDSResourceException::ThrowMissingResource(uint) { abort(); }
void CDSSimpleException::CDSSimpleException_Throw(uint, uint) { abort(); }
CDSException::CDSException() { abort(); }
ClassRegEntry* CDSException::GetObjectClassTable() { abort(); }
void CDSException::ReleaseObject() { abort(); }
CDSStreamException::CDSStreamException(uint, IDSStream*, DWORD) { abort(); }
ClassRegEntry* CDSStreamException::GetObjectClassTable() { abort(); }
const wchar_t* CDSStreamException::FormatMessage(const wchar_t*) { abort(); }

struct TestCase {
    uint size;
    uchar program[512];
};
struct StreamCase {
    int origin;
    int limit;
    int offset;
    int length;
};
#include "vm_cases.h"

static void checkStream(const StreamCase& test) {
    CDSStreamReference<CDSEasyMemStream> memory(
        static_cast<CDSEasyMemStream*>(ClassRegEntry::InitializeByClassId(0x27)));
    memory->CDSEasyMemStream_InitBackingBuffer(3, 4);
    memory->WriteBytes(streamBytes, sizeof(streamBytes));
    CDSStreamReference<CDSFilterStream> filter(
        static_cast<CDSFilterStream*>(ClassRegEntry::InitializeByClassId(9)));
    filter->BindSource(memory, test.origin, test.limit);
    printf("%d %d %d", memory->refCount, int(filter->GetSize()), int(memory->TellPosition()));
    uchar pair[2];
    filter->ReadBytes(pair, sizeof(pair));
    filter->Seek(1, IDSStream::SeekFromCurrent);
    const uchar marker = 0xab;
    filter->WriteBytes(&marker, sizeof(marker));
    printf(" %d %d %d %d %d", pair[0], pair[1], int(filter->TellPosition()),
           int(memory->TellPosition()), memory->GetBuffer()[test.origin + 3]);
    filter->Seek(1, IDSStream::SeekFromEnd);
    if (test.limit < 0)
        filter->SetSize(-1);
    printf(" %d %d %d", int(filter->TellPosition()), int(memory->TellPosition()),
           int(memory->GetSize()));
    CDSStreamReference<CDSEasyMemStream> copy(filter->CreateFromSlice(test.offset, test.length));
    int size = int(copy->GetSize());
    printf(" %d %d", size, int(copy->TellPosition()));
    for (int i = 0; i < size; ++i)
        printf(" %d", copy->GetBuffer()[i]);
    printf(" %d %d", int(filter->TellPosition()), int(memory->TellPosition()));
    filter->Close();
    printf(" %d %d", memory->refCount, filter->flags);
    filter.Clear();
    printf(" %d\n", memory->refCount);
}

static void checkObjects() {
    CDSEasyMemStream input(sizeof(objectBytes), 0);
    CDSEasyMemStream output(sizeof(objectBytes), 0);
    memcpy(input.GetBuffer(), objectBytes, sizeof(objectBytes));
    input.SetSize(sizeof(objectBytes));
    while (input.TellPosition() < input.GetSize()) {
        CDSObject* object = input.ReadObject();
        output.WriteObject(object);
        if (object)
            object->ReleaseObject();
    }
    printf("%d", int(input.TellPosition()));
    for (int i = 0; i < output.GetSize(); ++i)
        printf(" %d", output.GetBuffer()[i]);
    printf("\n");
}

static void checkStorage() {
    CDSEasyMemStream input(sizeof(storageBytes), 0);
    memcpy(input.GetBuffer(), storageBytes, sizeof(storageBytes));
    input.SetSize(sizeof(storageBytes));
    CDSStreamStorage alternate;
    CDSResourceSign* retained;
    {
        CDSStreamStorage storage(&input);
        CDSStrmResInfo* first = storage.GetInfo(42);
        printf("%d %d %d %d %d", storage.GetCount(), input.refCount, int(input.TellPosition()),
               first == storage.GetEntry(0), storage.GetInfo(99) == storage.GetEntry(2));
        CDSResourceSign* sign = static_cast<CDSResourceSign*>(storage.GetResource(42, 0));
        printf(" %d %d %d %d %d %d", sign->GetDate().Packed(), int(input.TellPosition()),
               sign->refCount, sign->info == first, first->resource == sign, first->owner == &storage);
        CDSObject* again = storage.GetResourceByIndex(0, &alternate);
        printf(" %d %d %d %d", again == sign, sign->refCount, first->owner == &storage,
               int(input.TellPosition()));
        again->ReleaseObject();
        printf(" %d", sign->refCount);
        sign->ReleaseObject();
        printf(" %d %d", first->resource == 0, first->owner == 0);

        retained = static_cast<CDSResourceSign*>(storage.GetResourceByIndex(1, &alternate));
        CDSStrmResInfo* second = storage.GetEntry(1);
        printf(" %d %d %d %d", retained->GetDate().Packed(), int(input.TellPosition()),
               retained->info == second, second->owner == &alternate);
    }
    // The collection detaches live objects when its metadata is destroyed.
    printf(" %d %d %d", input.refCount, retained->info == 0, retained->refCount);
    CDSEasyMemStream output(sizeof(storageBytes), 0);
    output.WriteObject(retained);
    retained->ReleaseObject();
    for (int i = 0; i < output.GetSize(); ++i)
        printf(" %d", output.GetBuffer()[i]);
    printf("\n");
}

int main() {
    for (uint i = 0; i < sizeof(cases) / sizeof(*cases); ++i) {
        CDSEasyMemStream input(cases[i].size, 0);
        memcpy(input.GetBuffer(), cases[i].program, cases[i].size);
        input.SetSize(cases[i].size);
        CDSScript script;
        script.Deserialize(&input);
        if (input.TellPosition() != cases[i].size)
            return 1;
        script.SetGlobalVar(0, -777);
        int below = script.CallExport(-1, 0, 0);
        int above = script.CallExport(1, 0, 0);
        int value = script.CallExport(0, sizeof(arguments) / sizeof(int), arguments);
        int global = script.GetGlobalVar(0);
        printf("%d %d %d %d %d\n", below, above, value, global, script.ReadI32());
    }
    for (uint i = 0; i < sizeof(streamCases) / sizeof(*streamCases); ++i)
        checkStream(streamCases[i]);
    checkObjects();
    checkStorage();
    return allocations ? 2 : 0;
}
