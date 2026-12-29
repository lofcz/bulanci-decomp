#include "CDSScript.h"

// !PROLOGUE BEGIN
#include "IDSStream.h"
#include "CDSEasyMemStream.h"
#include "Runtime.h"
#include "_Globals.h"
#include <malloc.h>
#include <string.h>

// !PROLOGUE END

// !FUNC 0x004382c0 BEGIN
/* 4382C0-4382CE 0000E */
int CDSScript::OpArgCount(CDSScript* script) {
    return script->frame->argumentCount;
}
// !FUNC 0x004382c0 END

// !FUNC 0x004382d0 BEGIN
/* 4382D0-4382DA 0000A */
int CDSScript::SetBytecodeIP(int offset) {
    return pc = offset;
}
// !FUNC 0x004382d0 END

// !FUNC 0x004382e0 BEGIN
/* 4382E0-4382ED 0000D */
int CDSScript::GetGlobalVar(int index) {
    return globals[index];
}
// !FUNC 0x004382e0 END

// !FUNC 0x004382f0 BEGIN
/* 4382F0-438301 00011 */
void CDSScript::SetGlobalVar(int index, int value) {
    globals[index] = value;
}
// !FUNC 0x004382f0 END

// !FUNC 0x00438310 BEGIN
/* 438310-43833E 0002E */
void CDSScript::CDSScript_InstallOpcodeTable(int first, Opcode* table, int count) {
    memcpy(opcodes + first, table, count * sizeof(Opcode));
    opcodeCount += count;
}
// !FUNC 0x00438310 END

// !FUNC 0x00438340 BEGIN
/* 438340-438343 00003 */
// Shared with other empty one-argument callbacks in the executable.
void CDSScript::Serialize(IDSStream*) {}
// !FUNC 0x00438340 END

// !FUNC 0x00438e40 BEGIN
/* 438E40-438F10 000D0 */
void CDSScript::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&bytecodeSize, sizeof(bytecodeSize));
    stream->ReadBytes(&exportCount, sizeof(exportCount));
    stream->ReadBytes(&globalCount, sizeof(globalCount));
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    bytecode.allocate(bytecodeSize);
    if (exportCount)
        exports = static_cast<uint*>(allocator->Runtime_MallocOrThrow(exportCount * sizeof(uint)));
    if (globalCount)
        globals = static_cast<int*>(allocator->Runtime_MallocOrThrow(globalCount * sizeof(int)));
    stream->ReadBytes(bytecode.get(), bytecodeSize);
    if (exportCount)
        stream->ReadBytes(exports, exportCount * sizeof(uint));
}
// !FUNC 0x00438e40 END

// !FUNC 0x00438350 BEGIN
/* 438350-438360 00010 */
int CDSScript::ReadI32() {
    int value = *reinterpret_cast<const int*>(bytecode.get() + pc);
    pc += sizeof(int);
    return value;
}
// !FUNC 0x00438350 END

// !FUNC 0x00438360 BEGIN
/* 438360-438371 00011 */
ushort CDSScript::ReadU16() {
    ushort value = *reinterpret_cast<const ushort*>(bytecode.get() + pc);
    pc += sizeof(ushort);
    return value;
}
// !FUNC 0x00438360 END

// !FUNC 0x00438380 BEGIN
/* 438380-438390 00010 */
uchar CDSScript::ReadU8() {
    uint offset = pc++;
    return bytecode.get()[offset];
}
// !FUNC 0x00438380 END

// !FUNC 0x00438390 BEGIN
/* 438390-4383D5 00045 */
CDSScript::CDSScript() {
    globalCount = 0;
    pc = 0;
    bytecodeSize = 0;
    returning = true;
    opcodeCount = 0;
    frame = 0;
    exportCount = 0;
    exports = 0;
    globals = 0;
    CDSScript_InstallOpcodeTable(0, reinterpret_cast<Opcode*>(&PTR_LAB_004b0118), 45);
}
// !FUNC 0x00438390 END

// !FUNC 0x004383e0 BEGIN
/* 4383E0-4383E6 00006 */
uchar* CDSScript::CDSScript_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b82dc);
}
// !FUNC 0x004383e0 END


// !FUNC 0x00438400 BEGIN
/* 438400-43848F 0008F */
CDSScript::~CDSScript() {
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    if (exports)
        allocator->Runtime_Free(exports);
    if (globals)
        allocator->Runtime_Free(globals);
}
// !FUNC 0x00438400 END

// !FUNC 0x00438490 BEGIN
/* 438490-438499 00009 */
int CDSScript::OpIntConst(CDSScript* script) {
    return script->ReadI32();
}
// !FUNC 0x00438490 END

// !FUNC 0x004384c0 BEGIN
/* 4384C0-4384D7 00017 */
int CDSScript::ReadSubExpr() {
    uint opcode = ReadU8();
    return opcodes[opcode](this);
}
// !FUNC 0x004384c0 END

// !FUNC 0x00438510 BEGIN
/* 438510-438520 00010 */
int CDSScript::OpGoto(CDSScript* script) {
    return script->SetBytecodeIP(script->ReadI32());
}
// !FUNC 0x00438510 END

// !FUNC 0x00438520 BEGIN
/* 438520-43853B 0001B */
int CDSScript::OpGetLocalVar(CDSScript* script) {
    Frame* current = script->frame;
    return current->slots[script->ReadU8()];
}
// !FUNC 0x00438520 END

// !FUNC 0x00438540 BEGIN
/* 438540-43856E 0002E */
int CDSScript::OpSetLocalVar(CDSScript* script) {
    Frame* current = script->frame;
    int index = script->ReadU8();
    current->slots[index] = script->ReadSubExpr();
    return current->slots[index];
}
// !FUNC 0x00438540 END

// !FUNC 0x00438570 BEGIN
/* 438570-438589 00019 */
int CDSScript::OpReturn(CDSScript* script) {
    Frame* current = script->frame;
    script->returning = true;
    return current->result = script->ReadSubExpr();
}
// !FUNC 0x00438570 END

// !FUNC 0x00438590 BEGIN
/* 438590-4385AD 0001D */
int CDSScript::OpGetArg(CDSScript* script) {
    Frame* current = script->frame;
    int index = script->ReadSubExpr();
    return current->slots[current->localCount + index];
}
// !FUNC 0x00438590 END

// !FUNC 0x00438830 BEGIN
/* 438830-438849 00019 */
int CDSScript::OpStrConst(CDSScript* script) {
    uint start = script->pc;
    while (script->ReadU16()) {}
    return reinterpret_cast<int>(script->bytecode.get() + start);
}
// !FUNC 0x00438830 END

// !FUNC 0x004388c0 BEGIN
/* 4388C0-4388DF 0001F */
int CDSScript::OpShiftRight(CDSScript* script) {
    uint value = script->ReadSubExpr();
    return value >> script->ReadSubExpr();
}
// !FUNC 0x004388c0 END

// !FUNC 0x004388e0 BEGIN
/* 4388E0-4388FF 0001F */
int CDSScript::OpShiftLeft(CDSScript* script) {
    uint value = script->ReadSubExpr();
    return value << script->ReadSubExpr();
}
// !FUNC 0x004388e0 END

// !FUNC 0x00438940 BEGIN
/* 438940-43894C 0000C */
int CDSScript::OpNot(CDSScript* script) {
    return ~script->ReadSubExpr();
}
// !FUNC 0x00438940 END

// !FUNC 0x00438950 BEGIN
/* 438950-43895C 0000C */
int CDSScript::OpNegate(CDSScript* script) {
    return -script->ReadSubExpr();
}
// !FUNC 0x00438950 END

// !FUNC 0x00438d10 BEGIN
/* 438D10-438D2D 0001D */
int CDSScript::OpSub(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs - script->ReadSubExpr();
}
// !FUNC 0x00438d10 END

// !FUNC 0x00438d70 BEGIN
/* 438D70-438DA0 00030 */
int CDSScript::OpClamp(CDSScript* script) {
    int upper = script->ReadSubExpr();
    int lower = script->ReadSubExpr();
    int value = script->ReadSubExpr();
    if (upper <= value)
        value = upper;
    if (lower > value)
        value = lower;
    return value;
}
// !FUNC 0x00438d70 END

// !FUNC 0x00438da0 BEGIN
/* 438DA0-438DBF 0001F */
int CDSScript::OpMin(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    return lhs <= rhs ? lhs : rhs;
}
// !FUNC 0x00438da0 END

// !FUNC 0x00438dc0 BEGIN
/* 438DC0-438DDF 0001F */
int CDSScript::OpMax(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    return lhs > rhs ? lhs : rhs;
}
// !FUNC 0x00438dc0 END

// !FUNC 0x004385b0 BEGIN
/* 4385B0-4385E9 00039 */
int CDSScript::OpIfEqual(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    int target = script->ReadI32();
    if (lhs == rhs) {
        script->SetBytecodeIP(target);
        return 1;
    }
    return 0;
}
// !FUNC 0x004385b0 END

// !FUNC 0x004385f0 BEGIN
/* 4385F0-438629 00039 */
int CDSScript::OpIfLess(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    int target = script->ReadI32();
    if (lhs < rhs) {
        script->SetBytecodeIP(target);
        return 1;
    }
    return 0;
}
// !FUNC 0x004385f0 END

// !FUNC 0x00438630 BEGIN
/* 438630-438669 00039 */
int CDSScript::OpIfGreater(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    int target = script->ReadI32();
    if (lhs > rhs) {
        script->SetBytecodeIP(target);
        return 1;
    }
    return 0;
}
// !FUNC 0x00438630 END

// !FUNC 0x00438670 BEGIN
/* 438670-4386A9 00039 */
int CDSScript::OpIfLessEqual(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    int target = script->ReadI32();
    if (lhs <= rhs) {
        script->SetBytecodeIP(target);
        return 1;
    }
    return 0;
}
// !FUNC 0x00438670 END

// !FUNC 0x004386b0 BEGIN
/* 4386B0-4386E9 00039 */
int CDSScript::OpIfGreaterEqual(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    int target = script->ReadI32();
    if (lhs >= rhs) {
        script->SetBytecodeIP(target);
        return 1;
    }
    return 0;
}
// !FUNC 0x004386b0 END

// !FUNC 0x004386f0 BEGIN
/* 4386F0-438729 00039 */
int CDSScript::OpIfNotEqual(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    int target = script->ReadI32();
    if (lhs != rhs) {
        script->SetBytecodeIP(target);
        return 1;
    }
    return 0;
}
// !FUNC 0x004386f0 END

// !FUNC 0x00438730 BEGIN
/* 438730-438786 00056 */
int CDSScript::OpSwitch(CDSScript* script) {
    int key = script->ReadSubExpr();
    int count = script->ReadU8();
    for (int i = 0; i < count; ++i) {
        int candidate = script->ReadI32();
        int target = script->ReadI32();
        if (candidate == key) {
            script->SetBytecodeIP(target);
            return i;
        }
    }
    return -1;
}
// !FUNC 0x00438730 END

// !FUNC 0x004384e0 BEGIN
/* 4384E0-43850B 0002B */
int CDSScript::OpSetGlobalVar(CDSScript* script) {
    uchar index = script->ReadU8();
    int value = script->ReadSubExpr();
    script->SetGlobalVar(index, value);
    return value;
}
// !FUNC 0x004384e0 END

// !FUNC 0x004387e0 BEGIN
/* 4387E0-43882A 0004A */
int CDSScript::OpStrDup(CDSScript* script) {
    wchar_t* value = reinterpret_cast<wchar_t*>(script->ReadSubExpr());
    if (value) {
        size_t bytes = (wcslen(value) + 1) * sizeof(wchar_t);
        void* copy = reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_MallocOrThrow(bytes);
        memcpy(copy, value, bytes);
        return reinterpret_cast<int>(copy);
    }
    return 0;
}
// !FUNC 0x004387e0 END

// !FUNC 0x00438850 BEGIN
/* 438850-43886B 0001B */
int CDSScript::OpStrFree(CDSScript* script) {
    void* value = reinterpret_cast<void*>(script->ReadSubExpr());
    if (value)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(value);
    return 0;
}
// !FUNC 0x00438850 END

// !FUNC 0x00438870 BEGIN
/* 438870-438893 00023 */
int CDSScript::OpStrLen(CDSScript* script) {
    const wchar_t* value = reinterpret_cast<const wchar_t*>(script->ReadSubExpr());
    return value ? wcslen(value) : 0;
}
// !FUNC 0x00438870 END

// !FUNC 0x00438de0 BEGIN
/* 438DE0-438E33 00053 */
int CDSScript::OpCall(CDSScript* script) {
    int args[256];
    int target = script->ReadI32();
    int count = script->ReadU8();
    for (int i = 0; i < count; ++i)
        args[i] = script->ReadSubExpr();
    return script->Run(target, count, args);
}
// !FUNC 0x00438de0 END

// !FUNC 0x004389f0 BEGIN
/* 4389F0-438A05 00015 */
int CDSScript::OpStrmDestroy(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    stream->Release();
    return 0;
}
// !FUNC 0x004389f0 END

// !FUNC 0x00438a10 BEGIN
/* 438A10-438A47 00037 */
int CDSScript::OpStrmWrite(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    int value = script->ReadSubExpr();
    int size = script->ReadSubExpr();
    stream->WriteBytes(&value, size);
    return reinterpret_cast<int>(stream);
}
// !FUNC 0x00438a10 END

// !FUNC 0x00438a50 BEGIN
/* 438A50-438A86 00036 */
int CDSScript::OpStrmRead(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    int value = 0;
    int size = script->ReadSubExpr();
    stream->ReadBytes(&value, size);
    return value;
}
// !FUNC 0x00438a50 END

// !FUNC 0x00438a90 BEGIN
/* 438A90-438AB9 00029 */
int CDSScript::OpStrmSeek(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    int offset = script->ReadSubExpr();
    stream->Seek(offset, 0);
    return reinterpret_cast<int>(stream);
}
// !FUNC 0x00438a90 END

// !FUNC 0x00438ac0 BEGIN
/* 438AC0-438AE7 00027 */
int CDSScript::OpStrmSetSize(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    int size = script->ReadSubExpr();
    stream->SetSize(size);
    return reinterpret_cast<int>(stream);
}
// !FUNC 0x00438ac0 END

// !FUNC 0x00438af0 BEGIN
/* 438AF0-438B02 00012 */
int CDSScript::OpStrmGetPos(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    return static_cast<int>(stream->TellPosition());
}
// !FUNC 0x00438af0 END

// !FUNC 0x00438b10 BEGIN
/* 438B10-438B22 00012 */
int CDSScript::OpStrmGetSize(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    return static_cast<int>(stream->GetSize());
}
// !FUNC 0x00438b10 END

// !FUNC 0x004388a0 BEGIN
/* 4388A0-4388BD 0001D */
int CDSScript::OpStrCharAt(CDSScript* script) {
    const wchar_t* text = reinterpret_cast<const wchar_t*>(script->ReadSubExpr());
    return text[script->ReadSubExpr()];
}
// !FUNC 0x004388a0 END

// !FUNC 0x00438900 BEGIN
/* 438900-43891B 0001B */
int CDSScript::OpAnd(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs & script->ReadSubExpr();
}
// !FUNC 0x00438900 END

// !FUNC 0x00438920 BEGIN
/* 438920-43893B 0001B */
int CDSScript::OpOr(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs | script->ReadSubExpr();
}
// !FUNC 0x00438920 END

// !FUNC 0x00438cb0 BEGIN
/* 438CB0-438CE6 00036 */
int CDSScript::OpRand(CDSScript* script) {
    int lower = script->ReadSubExpr();
    int upper = script->ReadSubExpr();
    return lower + Runtime::MSVCRT::_rand() * (upper - lower + 1) / 32768;
}
// !FUNC 0x00438cb0 END

// !FUNC 0x00438cf0 BEGIN
/* 438CF0-438D0B 0001B */
int CDSScript::OpAdd(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs + script->ReadSubExpr();
}
// !FUNC 0x00438cf0 END

// !FUNC 0x00438d30 BEGIN
/* 438D30-438D4C 0001C */
int CDSScript::OpMul(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs * script->ReadSubExpr();
}
// !FUNC 0x00438d30 END

// !FUNC 0x00438d50 BEGIN
/* 438D50-438D70 00020 */
int CDSScript::OpDiv(CDSScript* script) {
    int dividend = script->ReadSubExpr();
    return dividend / script->ReadSubExpr();
}
// !FUNC 0x00438d50 END

// !FUNC 0x00438b30 BEGIN
/* 438B30-438C3B 0010B */
int CDSScript::Run(uint target, int argumentCount, int* args) {
    Frame current;
    current.savedPc = pc;
    pc = target;
    current.localCount = ReadU8();
    current.argumentCount = argumentCount;
    current.slots = 0;
    current.result = 0;
    int total = current.localCount + argumentCount;
    if (total)
        current.slots = static_cast<int*>(_alloca(total * sizeof(int)));
    if (argumentCount)
        memcpy(current.slots + current.localCount, args, argumentCount * sizeof(int));
    current.previous = frame;
    frame = &current;
    try {
        returning = false;
        while (!returning)
            ReadSubExpr();
    } catch (...) {
        frame = current.previous;
        throw;
    }
    frame = current.previous;
    pc = current.savedPc;
    returning = false;
    return current.result;
}
// !FUNC 0x00438b30 END

// !FUNC 0x004384a0 BEGIN
/* 4384A0-4384B9 00019 */
int CDSScript::OpGetGlobalVar(CDSScript* script) {
    return script->GetGlobalVar(script->ReadU8());
}
// !FUNC 0x004384a0 END

// !FUNC 0x00438960 BEGIN
/* 438960-4389EC 0008C */
int CDSScript::OpStrmCreateMem(CDSScript* script) {
    int capacity = script->ReadSubExpr();
    IDSStream* stream = new CDSEasyMemStream(capacity, script->ReadSubExpr());
    return reinterpret_cast<int>(stream);
}
// !FUNC 0x00438960 END

// !FUNC 0x00438c40 BEGIN
/* 438C40-438C61 00021 */
int CDSScript::CallExport(int index, int argumentCount, int* args) {
    if (index < 0 || index >= exportCount)
        return 0;
    return Run(exports[index], argumentCount, args);
}
// !FUNC 0x00438c40 END
