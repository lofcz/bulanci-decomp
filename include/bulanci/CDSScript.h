#ifndef _C_D_S_SCRIPT
#define _C_D_S_SCRIPT

#include "IDSStreamable.h"
#include "CDSHeapBuffer.h"

class CDSScript : public CDSObject::VirtualBase, public IDSStreamable {
	struct Frame {
		uint savedPc;
		int localCount;
		int argumentCount;
		int* slots;
		int result;
		Frame* previous;
	};
	typedef int (__cdecl *Opcode)(CDSScript*);

	uint pc;
	uint bytecodeSize;
	CDSHeapBuffer bytecode;
	uint globalCount;
	int* globals;
	int exportCount;
	uint* exports;
	bool returning;
	int opcodeCount;
	Opcode opcodes[256];
	Frame* frame;

public:
	// !DECL 0x004382c0 BEGIN
	/* 4382C0 */ static int OpArgCount(CDSScript* script);
	// !DECL 0x004382c0 END
	// !DECL 0x004382d0 BEGIN
	/* 4382D0 */ int SetBytecodeIP(int offset);
	// !DECL 0x004382d0 END
	// !DECL 0x004382e0 BEGIN
	/* 4382E0 */ int GetGlobalVar(int index);
	// !DECL 0x004382e0 END
	// !DECL 0x004382f0 BEGIN
	/* 4382F0 */ void SetGlobalVar(int index, int value);
	// !DECL 0x004382f0 END
	// !DECL 0x00438310 BEGIN
	/* 438310 */ void CDSScript_InstallOpcodeTable(int first, Opcode* table, int count);
	// !DECL 0x00438310 END
	// !DECL 0x00438340 BEGIN
	/* 438340 */ virtual void Serialize(IDSStream* stream);
	// !DECL 0x00438340 END
	// !DECL 0x00438e40 BEGIN
	/* 438E40 */ virtual void Deserialize(IDSStream* stream);
	// !DECL 0x00438e40 END
	// !DECL 0x00438350 BEGIN
	/* 438350 */ int ReadI32();
	// !DECL 0x00438350 END
	// !DECL 0x00438360 BEGIN
	/* 438360 */ ushort ReadU16();
	// !DECL 0x00438360 END
	// !DECL 0x00438380 BEGIN
	/* 438380 */ uchar ReadU8();
	// !DECL 0x00438380 END
	// !DECL 0x00438390 BEGIN
	/* 438390 */ CDSScript();
	// !DECL 0x00438390 END
	// !DECL 0x004383e0 BEGIN
	/* 4383E0 */ uchar* CDSScript_GetTypeInfo();
	// !DECL 0x004383e0 END
	// !DECL 0x004383f0 BEGIN
	/* 4383F0 */ void* CDSScript_AdjustOffsetDtor(uchar flags);
	// !DECL 0x004383f0 END
	// !DECL 0x00438400 BEGIN
	/* 438400 */ void CDSScript_dtor();
	// !DECL 0x00438400 END
	// !DECL 0x00438490 BEGIN
	/* 438490 */ static int OpIntConst(CDSScript* script);
	// !DECL 0x00438490 END
	// !DECL 0x004384c0 BEGIN
	/* 4384C0 */ int ReadSubExpr();
	// !DECL 0x004384c0 END
	// !DECL 0x00438510 BEGIN
	/* 438510 */ static int OpGoto(CDSScript* script);
	// !DECL 0x00438510 END
	// !DECL 0x00438520 BEGIN
	/* 438520 */ static int OpGetLocalVar(CDSScript* script);
	// !DECL 0x00438520 END
	// !DECL 0x00438540 BEGIN
	/* 438540 */ static int OpSetLocalVar(CDSScript* script);
	// !DECL 0x00438540 END
	// !DECL 0x00438570 BEGIN
	/* 438570 */ static int OpReturn(CDSScript* script);
	// !DECL 0x00438570 END
	// !DECL 0x00438590 BEGIN
	/* 438590 */ static int OpGetArg(CDSScript* script);
	// !DECL 0x00438590 END
	// !DECL 0x00438830 BEGIN
	/* 438830 */ static int OpStrConst(CDSScript* script);
	// !DECL 0x00438830 END
	// !DECL 0x004388c0 BEGIN
	/* 4388C0 */ static int OpShiftRight(CDSScript* script);
	// !DECL 0x004388c0 END
	// !DECL 0x004388e0 BEGIN
	/* 4388E0 */ static int OpShiftLeft(CDSScript* script);
	// !DECL 0x004388e0 END
	// !DECL 0x00438940 BEGIN
	/* 438940 */ static int OpNot(CDSScript* script);
	// !DECL 0x00438940 END
	// !DECL 0x00438950 BEGIN
	/* 438950 */ static int OpNegate(CDSScript* script);
	// !DECL 0x00438950 END
	// !DECL 0x00438d10 BEGIN
	/* 438D10 */ static int OpSub(CDSScript* script);
	// !DECL 0x00438d10 END
	// !DECL 0x00438d70 BEGIN
	/* 438D70 */ static int OpClamp(CDSScript* script);
	// !DECL 0x00438d70 END
	// !DECL 0x00438da0 BEGIN
	/* 438DA0 */ static int OpMin(CDSScript* script);
	// !DECL 0x00438da0 END
	// !DECL 0x00438dc0 BEGIN
	/* 438DC0 */ static int OpMax(CDSScript* script);
	// !DECL 0x00438dc0 END
	// !DECL 0x004385b0 BEGIN
	/* 4385B0 */ static int OpIfEqual(CDSScript* script);
	// !DECL 0x004385b0 END
	// !DECL 0x004385f0 BEGIN
	/* 4385F0 */ static int OpIfLess(CDSScript* script);
	// !DECL 0x004385f0 END
	// !DECL 0x00438630 BEGIN
	/* 438630 */ static int OpIfGreater(CDSScript* script);
	// !DECL 0x00438630 END
	// !DECL 0x00438670 BEGIN
	/* 438670 */ static int OpIfLessEqual(CDSScript* script);
	// !DECL 0x00438670 END
	// !DECL 0x004386b0 BEGIN
	/* 4386B0 */ static int OpIfGreaterEqual(CDSScript* script);
	// !DECL 0x004386b0 END
	// !DECL 0x004386f0 BEGIN
	/* 4386F0 */ static int OpIfNotEqual(CDSScript* script);
	// !DECL 0x004386f0 END
	// !DECL 0x00438730 BEGIN
	/* 438730 */ static int OpSwitch(CDSScript* script);
	// !DECL 0x00438730 END
	// !DECL 0x004384e0 BEGIN
	/* 4384E0 */ static int OpSetGlobalVar(CDSScript* script);
	// !DECL 0x004384e0 END
	// !DECL 0x004387e0 BEGIN
	/* 4387E0 */ static int OpStrDup(CDSScript* script);
	// !DECL 0x004387e0 END
	// !DECL 0x00438850 BEGIN
	/* 438850 */ static int OpStrFree(CDSScript* script);
	// !DECL 0x00438850 END
	// !DECL 0x00438870 BEGIN
	/* 438870 */ static int OpStrLen(CDSScript* script);
	// !DECL 0x00438870 END
	// !DECL 0x00438de0 BEGIN
	/* 438DE0 */ static int OpCall(CDSScript* script);
	// !DECL 0x00438de0 END
	// !DECL 0x004389f0 BEGIN
	/* 4389F0 */ static int OpStrmDestroy(CDSScript* script);
	// !DECL 0x004389f0 END
	// !DECL 0x00438a10 BEGIN
	/* 438A10 */ static int OpStrmWrite(CDSScript* script);
	// !DECL 0x00438a10 END
	// !DECL 0x00438a50 BEGIN
	/* 438A50 */ static int OpStrmRead(CDSScript* script);
	// !DECL 0x00438a50 END
	// !DECL 0x00438a90 BEGIN
	/* 438A90 */ static int OpStrmSeek(CDSScript* script);
	// !DECL 0x00438a90 END
	// !DECL 0x00438ac0 BEGIN
	/* 438AC0 */ static int OpStrmSetSize(CDSScript* script);
	// !DECL 0x00438ac0 END
	// !DECL 0x00438af0 BEGIN
	/* 438AF0 */ static int OpStrmGetPos(CDSScript* script);
	// !DECL 0x00438af0 END
	// !DECL 0x00438b10 BEGIN
	/* 438B10 */ static int OpStrmGetSize(CDSScript* script);
	// !DECL 0x00438b10 END
	// !DECL 0x004388a0 BEGIN
	/* 4388A0 */ static int OpStrCharAt(CDSScript* script);
	// !DECL 0x004388a0 END
	// !DECL 0x00438900 BEGIN
	/* 438900 */ static int OpAnd(CDSScript* script);
	// !DECL 0x00438900 END
	// !DECL 0x00438920 BEGIN
	/* 438920 */ static int OpOr(CDSScript* script);
	// !DECL 0x00438920 END
	// !DECL 0x00438cb0 BEGIN
	/* 438CB0 */ static int OpRand(CDSScript* script);
	// !DECL 0x00438cb0 END
	// !DECL 0x00438cf0 BEGIN
	/* 438CF0 */ static int OpAdd(CDSScript* script);
	// !DECL 0x00438cf0 END
	// !DECL 0x00438d30 BEGIN
	/* 438D30 */ static int OpMul(CDSScript* script);
	// !DECL 0x00438d30 END
	// !DECL 0x00438d50 BEGIN
	/* 438D50 */ static int OpDiv(CDSScript* script);
	// !DECL 0x00438d50 END
	// !DECL 0x00438b30 BEGIN
	/* 438B30 */ int Run(uint target, int argumentCount, int* args);
	// !DECL 0x00438b30 END
	// !DECL 0x004384a0 BEGIN
	/* 4384A0 */ static int OpGetGlobalVar(CDSScript* script);
	// !DECL 0x004384a0 END
	// !DECL 0x00438c40 BEGIN
	/* 438C40 */ int CallExport(int index, int argumentCount, int* args);
	// !DECL 0x00438c40 END
	// !DECL 0x00438c90 BEGIN
	/* 438C90 */ void* CDSScript_ScalarDeletingDtor(uchar flags);
	// !DECL 0x00438c90 END
};

STATIC_ASSERT(sizeof(CDSScript) == 0x430);

#endif
