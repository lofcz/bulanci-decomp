#pragma once

#include "IDSStreamable.h"
#include "CDSHeapBuffer.h"

class CDSScript : public CDSObject, public IDSStreamable {
    static CDSInterfaceLink streamableLink;

public:
    typedef int (__cdecl *Opcode)(CDSScript*);
    DS_DECLARE_CLASS(CDSScript);
    enum { FirstCustomOpcode = 45, MaxOpcodes = 256, MaxArguments = 256 };

private:
    struct Frame {
        uint savedPc;
        int localCount;
        int argumentCount;
        int* slots;
        int result;
        Frame* previous;

        int* Arguments() const { return slots + localCount; }
    };

    uint pc;
    uint bytecodeSize;
    CDSHeapBuffer bytecode;
    uint globalCount;
    int* globals;
    int exportCount;
    uint* exports;
    bool returning;
    int opcodeCount;
    Opcode opcodes[MaxOpcodes];
    Frame* frame;

    template<class T>
    T ReadImmediate();
    int JumpIf(bool condition);

public:
    CDSScript();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual void Serialize(IDSStream* stream);
    virtual void Deserialize(IDSStream* stream);
    virtual ~CDSScript();

    int SetBytecodeIP(int offset);
    int GetGlobalVar(int index);
    void SetGlobalVar(int index, int value);
    void InstallOpcodeTable(int first, Opcode* table, int count);
    int Run(uint target, int argumentCount, int* args);
    int CallExport(int index, int argumentCount, int* args);

    int ReadI32();
    ushort ReadU16();
    uchar ReadU8();
    int ReadSubExpr();
    uchar ReadByteExpr() { return static_cast<uchar>(ReadSubExpr()); }
    bool ReadBoolExpr() { return ReadSubExpr() != 0; }
    uint ReadResourceId() { return static_cast<uint>(ReadI32()); }

    POINT ReadPosition() {
        POINT position;
        position.x = ReadSubExpr();
        position.y = ReadSubExpr();
        return position;
    }

    void ReadBounds(RECT& bounds) {
        bounds.left = ReadSubExpr();
        bounds.top = ReadSubExpr();
        bounds.right = ReadSubExpr();
        bounds.bottom = ReadSubExpr();
    }

    template<class T>
    T* ReadPointer() {
        return reinterpret_cast<T*>(ReadSubExpr());
    }

    static int ScriptValue(const void* pointer) { return reinterpret_cast<int>(pointer); }

private:
    static Opcode baseOpcodes[];

    static int OpIntConst(CDSScript* script);
    static int OpRand(CDSScript* script);
    static int OpGetGlobalVar(CDSScript* script);
    static int OpGetLocalVar(CDSScript* script);
    static int OpAdd(CDSScript* script);
    static int OpSub(CDSScript* script);
    static int OpMul(CDSScript* script);
    static int OpDiv(CDSScript* script);
    static int OpClamp(CDSScript* script);
    static int OpMin(CDSScript* script);
    static int OpMax(CDSScript* script);
    static int OpSetGlobalVar(CDSScript* script);
    static int OpSetLocalVar(CDSScript* script);
    static int OpGoto(CDSScript* script);
    static int OpCall(CDSScript* script);
    static int OpArgCount(CDSScript* script);
    static int OpGetArg(CDSScript* script);
    static int OpReturn(CDSScript* script);
    static int OpIfEqual(CDSScript* script);
    static int OpIfLess(CDSScript* script);
    static int OpIfGreater(CDSScript* script);
    static int OpIfLessEqual(CDSScript* script);
    static int OpIfGreaterEqual(CDSScript* script);
    static int OpIfNotEqual(CDSScript* script);
    static int OpSwitch(CDSScript* script);
    static int OpSelect(CDSScript* script);
    static int OpStrDup(CDSScript* script);
    static int OpStrConst(CDSScript* script);
    static int OpStrFree(CDSScript* script);
    static int OpStrLen(CDSScript* script);
    static int OpStrCharAt(CDSScript* script);
    static int OpShiftRight(CDSScript* script);
    static int OpShiftLeft(CDSScript* script);
    static int OpAnd(CDSScript* script);
    static int OpOr(CDSScript* script);
    static int OpNot(CDSScript* script);
    static int OpNegate(CDSScript* script);
    static int OpStrmCreateMem(CDSScript* script);
    static int OpStrmDestroy(CDSScript* script);
    static int OpStrmWrite(CDSScript* script);
    static int OpStrmRead(CDSScript* script);
    static int OpStrmSeek(CDSScript* script);
    static int OpStrmSetSize(CDSScript* script);
    static int OpStrmGetPos(CDSScript* script);
    static int OpStrmGetSize(CDSScript* script);
};

C_ASSERT(sizeof(CDSScript) == 0x430);
