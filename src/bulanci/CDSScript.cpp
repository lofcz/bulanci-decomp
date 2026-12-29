#include "CDSScript.h"
#include "CDSAllocator.h"
#include "CDSClassRegistry.h"
#include "IDSStream.h"
#include "CDSEasyMemStream.h"
#include "CDSException.h"
#include <stdlib.h>
#include <malloc.h>
#include <string.h>

static CDSScript::Opcode baseOpcodes[] = {
    CDSScript::OpIntConst, CDSScript::OpRand, CDSScript::OpGetGlobalVar,
    CDSScript::OpGetLocalVar, CDSScript::OpAdd, CDSScript::OpSub,
    CDSScript::OpMul, CDSScript::OpDiv, CDSScript::OpClamp, CDSScript::OpMin,
    CDSScript::OpMax, CDSScript::OpSetGlobalVar, CDSScript::OpSetLocalVar,
    CDSScript::OpGoto, CDSScript::OpCall, CDSScript::OpArgCount,
    CDSScript::OpGetArg, CDSScript::OpReturn, CDSScript::OpIfEqual,
    CDSScript::OpIfLess, CDSScript::OpIfGreater, CDSScript::OpIfLessEqual,
    CDSScript::OpIfGreaterEqual, CDSScript::OpIfNotEqual, CDSScript::OpSwitch,
    CDSScript::OpSelect, CDSScript::OpStrDup, CDSScript::OpStrConst, CDSScript::OpStrFree,
    CDSScript::OpStrLen, CDSScript::OpStrCharAt, CDSScript::OpShiftRight,
    CDSScript::OpShiftLeft, CDSScript::OpAnd, CDSScript::OpOr,
    CDSScript::OpNot, CDSScript::OpNegate, CDSScript::OpStrmCreateMem,
    CDSScript::OpStrmDestroy, CDSScript::OpStrmWrite, CDSScript::OpStrmRead,
    CDSScript::OpStrmSeek, CDSScript::OpStrmSetSize, CDSScript::OpStrmGetPos,
    CDSScript::OpStrmGetSize
};

ClassRegEntry scriptClass(0x3b, &objectClass, CDSScript::CreateObject);

CDSInterfaceLink scriptStreamable(&scriptClass, &streamableInterface,
    CastClassInterface<CDSScript, IDSStreamable>);

int CDSScript::OpArgCount(CDSScript* script) {
    return script->frame->argumentCount;
}

int CDSScript::SetBytecodeIP(int offset) {
    return pc = offset;
}

int CDSScript::GetGlobalVar(int index) {
    return globals[index];
}

void CDSScript::SetGlobalVar(int index, int value) {
    globals[index] = value;
}

void CDSScript::CDSScript_InstallOpcodeTable(int first, Opcode* table, int count) {
    memcpy(opcodes + first, table, count * sizeof(Opcode));
    opcodeCount += count;
}

void CDSScript::Serialize(IDSStream*) {}

void CDSScript::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&bytecodeSize, sizeof(bytecodeSize));
    stream->ReadBytes(&exportCount, sizeof(exportCount));
    stream->ReadBytes(&globalCount, sizeof(globalCount));
    bytecode.allocate(bytecodeSize);
    if (exportCount)
        exports = static_cast<uint*>(dsAllocator.Allocate(exportCount * sizeof(uint)));
    if (globalCount)
        globals = static_cast<int*>(dsAllocator.Allocate(globalCount * sizeof(int)));
    stream->ReadBytes(bytecode.get(), bytecodeSize);
    if (exportCount)
        stream->ReadBytes(exports, exportCount * sizeof(uint));
}

int CDSScript::ReadI32() {
    int value = *reinterpret_cast<const int*>(bytecode.get() + pc);
    pc += sizeof(int);
    return value;
}

ushort CDSScript::ReadU16() {
    ushort value = *reinterpret_cast<const ushort*>(bytecode.get() + pc);
    pc += sizeof(ushort);
    return value;
}

uchar CDSScript::ReadU8() {
    uint offset = pc++;
    return bytecode.get()[offset];
}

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
    CDSScript_InstallOpcodeTable(0, baseOpcodes, sizeof(baseOpcodes) / sizeof(*baseOpcodes));
}

ClassRegEntry* CDSScript::GetObjectClassTable() {
    return &scriptClass;
}

CDSScript::~CDSScript() {
    if (exports)
        dsAllocator.Free(exports);
    if (globals)
        dsAllocator.Free(globals);
}

int CDSScript::OpIntConst(CDSScript* script) {
    return script->ReadI32();
}

int CDSScript::ReadSubExpr() {
    uint opcode = ReadU8();
    return opcodes[opcode](this);
}

int CDSScript::OpGoto(CDSScript* script) {
    return script->SetBytecodeIP(script->ReadI32());
}

int CDSScript::OpGetLocalVar(CDSScript* script) {
    Frame* current = script->frame;
    return current->slots[script->ReadU8()];
}

int CDSScript::OpSetLocalVar(CDSScript* script) {
    Frame* current = script->frame;
    int index = script->ReadU8();
    current->slots[index] = script->ReadSubExpr();
    return current->slots[index];
}

int CDSScript::OpReturn(CDSScript* script) {
    Frame* current = script->frame;
    script->returning = true;
    return current->result = script->ReadSubExpr();
}

int CDSScript::OpGetArg(CDSScript* script) {
    Frame* current = script->frame;
    int index = script->ReadSubExpr();
    return current->slots[current->localCount + index];
}

int CDSScript::OpStrConst(CDSScript* script) {
    uint start = script->pc;
    while (script->ReadU16()) {}
    return reinterpret_cast<int>(script->bytecode.get() + start);
}

int CDSScript::OpShiftRight(CDSScript* script) {
    uint value = script->ReadSubExpr();
    return value >> script->ReadSubExpr();
}

int CDSScript::OpShiftLeft(CDSScript* script) {
    uint value = script->ReadSubExpr();
    return value << script->ReadSubExpr();
}

int CDSScript::OpNot(CDSScript* script) {
    return ~script->ReadSubExpr();
}

int CDSScript::OpNegate(CDSScript* script) {
    return -script->ReadSubExpr();
}

int CDSScript::OpSub(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs - script->ReadSubExpr();
}

int CDSScript::OpClamp(CDSScript* script) {
    int upper = script->ReadSubExpr();
    int lower = script->ReadSubExpr();
    int value = script->ReadSubExpr();
    const int capped = upper <= value ? upper : value;
    return lower > capped ? lower : capped;
}

int CDSScript::OpMin(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    return lhs <= rhs ? lhs : rhs;
}

int CDSScript::OpMax(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    int rhs = script->ReadSubExpr();
    return lhs > rhs ? lhs : rhs;
}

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

int CDSScript::OpSelect(CDSScript* script) {
    int key = script->ReadSubExpr();
    int count = script->ReadU8();
    int result = -1;
    for (int i = 0; i < count; ++i) {
        int candidate = script->ReadI32();
        int value = script->ReadI32();
        if (candidate == key)
            result = value;
    }
    return result;
}

int CDSScript::OpSetGlobalVar(CDSScript* script) {
    uchar index = script->ReadU8();
    int value = script->ReadSubExpr();
    script->SetGlobalVar(index, value);
    return value;
}

int CDSScript::OpStrDup(CDSScript* script) {
    wchar_t* value = reinterpret_cast<wchar_t*>(script->ReadSubExpr());
    if (value) {
        size_t bytes = (wcslen(value) + 1) * sizeof(wchar_t);
        void* copy = dsAllocator.Allocate(bytes);
        memcpy(copy, value, bytes);
        return reinterpret_cast<int>(copy);
    }
    return 0;
}

int CDSScript::OpStrFree(CDSScript* script) {
    void* value = reinterpret_cast<void*>(script->ReadSubExpr());
    if (value)
        dsAllocator.Free(value);
    return 0;
}

int CDSScript::OpStrLen(CDSScript* script) {
    const wchar_t* value = reinterpret_cast<const wchar_t*>(script->ReadSubExpr());
    return value ? wcslen(value) : 0;
}

int CDSScript::OpCall(CDSScript* script) {
    int args[256];
    int target = script->ReadI32();
    int count = script->ReadU8();
    for (int i = 0; i < count; ++i)
        args[i] = script->ReadSubExpr();
    return script->Run(target, count, args);
}

int CDSScript::OpStrmDestroy(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    stream->Release();
    return 0;
}

int CDSScript::OpStrmWrite(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    int value = script->ReadSubExpr();
    int size = script->ReadSubExpr();
    stream->WriteBytes(&value, size);
    return reinterpret_cast<int>(stream);
}

int CDSScript::OpStrmRead(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    int value = 0;
    int size = script->ReadSubExpr();
    stream->ReadBytes(&value, size);
    return value;
}

int CDSScript::OpStrmSeek(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    int offset = script->ReadSubExpr();
    stream->Seek(offset, 0);
    return reinterpret_cast<int>(stream);
}

int CDSScript::OpStrmSetSize(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    int size = script->ReadSubExpr();
    stream->SetSize(size);
    return reinterpret_cast<int>(stream);
}

int CDSScript::OpStrmGetPos(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    return static_cast<int>(stream->TellPosition());
}

int CDSScript::OpStrmGetSize(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    return static_cast<int>(stream->GetSize());
}

int CDSScript::OpStrCharAt(CDSScript* script) {
    const wchar_t* text = reinterpret_cast<const wchar_t*>(script->ReadSubExpr());
    return text[script->ReadSubExpr()];
}

int CDSScript::OpAnd(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs & script->ReadSubExpr();
}

int CDSScript::OpOr(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs | script->ReadSubExpr();
}

void* CDSScript::CreateObject() {
    return new CDSScript;
}

int CDSScript::OpRand(CDSScript* script) {
    int lower = script->ReadSubExpr();
    int upper = script->ReadSubExpr();
    return lower + rand() * (upper - lower + 1) / 32768;
}

int CDSScript::OpAdd(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs + script->ReadSubExpr();
}

int CDSScript::OpMul(CDSScript* script) {
    int lhs = script->ReadSubExpr();
    return lhs * script->ReadSubExpr();
}

int CDSScript::OpDiv(CDSScript* script) {
    int dividend = script->ReadSubExpr();
    return dividend / script->ReadSubExpr();
}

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
    } catch (CDSException*) {
        frame = current.previous;
        throw;
    }
    frame = current.previous;
    pc = current.savedPc;
    returning = false;
    return current.result;
}

int CDSScript::OpGetGlobalVar(CDSScript* script) {
    return script->GetGlobalVar(script->ReadU8());
}

int CDSScript::OpStrmCreateMem(CDSScript* script) {
    int capacity = script->ReadSubExpr();
    IDSStream* stream = new CDSEasyMemStream(capacity, script->ReadSubExpr());
    return reinterpret_cast<int>(stream);
}

int CDSScript::CallExport(int index, int argumentCount, int* args) {
    if (index < 0 || index >= exportCount)
        return 0;
    return Run(exports[index], argumentCount, args);
}
