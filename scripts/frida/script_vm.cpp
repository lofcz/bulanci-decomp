// Native half of script_vm.py. Use the matched CDSScript unit unmodified.
#include "CDSScript.h"
#include "CDSEasyMemStream.h"
#include "CDSSimpleException.h"
#include "CDSStreamException.h"
#include "Runtime.h"
#include <malloc.h>
#include <string.h>

extern "C" int __cdecl printf(const char*, ...);
extern "C" int __cdecl rand();
extern "C" __declspec(noreturn) void __cdecl abort();

// Supply the allocator and data symbols normally provided by the game.
extern "C" {
    CDSAllocator DAT_004b7c94;
    ClassRegEntry DAT_004b7bfc(1, 0, 0);
    uchar PTR_DAT_004afd18;
    extern const CDSObject::Vtable CDSObject_vftable = {};

    int (__cdecl *baseOpcodes[45])(CDSScript*) = {
        CDSScript::OpIntConst, CDSScript::OpRand, CDSScript::OpGetGlobalVar,
        CDSScript::OpGetLocalVar, CDSScript::OpAdd, CDSScript::OpSub,
        CDSScript::OpMul, CDSScript::OpDiv, CDSScript::OpClamp, CDSScript::OpMin,
        CDSScript::OpMax, CDSScript::OpSetGlobalVar, CDSScript::OpSetLocalVar,
        CDSScript::OpGoto, CDSScript::OpCall, CDSScript::OpArgCount,
        CDSScript::OpGetArg, CDSScript::OpReturn, CDSScript::OpIfEqual,
        CDSScript::OpIfLess, CDSScript::OpIfGreater, CDSScript::OpIfLessEqual,
        CDSScript::OpIfGreaterEqual, CDSScript::OpIfNotEqual, CDSScript::OpSwitch,
        0, CDSScript::OpStrDup, CDSScript::OpStrConst, CDSScript::OpStrFree,
        CDSScript::OpStrLen, CDSScript::OpStrCharAt, CDSScript::OpShiftRight,
        CDSScript::OpShiftLeft, CDSScript::OpAnd, CDSScript::OpOr,
        CDSScript::OpNot, CDSScript::OpNegate, CDSScript::OpStrmCreateMem,
        CDSScript::OpStrmDestroy, CDSScript::OpStrmWrite, CDSScript::OpStrmRead,
        CDSScript::OpStrmSeek, CDSScript::OpStrmSetSize, CDSScript::OpStrmGetPos,
        CDSScript::OpStrmGetSize
    };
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
uchar* IDSStreamable::GetInterfaceTypeInfo() { abort(); }
uchar* IDSReferenced::GetInterfaceTypeInfo() { abort(); }
uchar* IDSStream::GetInterfaceTypeInfo() { abort(); }
void CDsString::Header::Release() { abort(); }
void CDsString::Write(IDSStream*) const { abort(); }
void CDsString::WriteLine(IDSStream*, const wchar_t*) const { abort(); }
CDsString& CDsString::Assign(const wchar_t*) { abort(); }
CDsString& CDsString::Assign(long) { abort(); }
void CDSSimpleException::CDSSimpleException_Throw(uint, uint) { abort(); }
CDSException* CDSException::Initialize() { abort(); }
CDSStreamException::CDSStreamException(uint, IDSStream*, DWORD) { abort(); }

struct TestCase {
    uint size;
    uchar program[512];
};
#include "vm_cases.h"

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
    return allocations ? 2 : 0;
}
