#include "CDSScript.h"

// !PROLOGUE BEGIN
#include "Runtime.h"
// !PROLOGUE END

// !FUNC 0x004382c0 BEGIN
/* 4382C0-4382CE 0000E */
int CDSScript::OpArgCount(CDSScript* script) {
    return script->frame->argumentCount;
}
// !FUNC 0x004382c0 END

// !FUNC 0x004382d0 BEGIN
/* 4382D0-4382DA 0000A */
__declspec(noinline) int CDSScript::SetBytecodeIP(int offset) {
    return pc = offset;
}
// !FUNC 0x004382d0 END

// !FUNC 0x00438310 BEGIN
/* 438310-43833E 0002E */
__declspec(noinline) void CDSScript::CDSScript_InstallOpcodeTable(int first, Opcode* table, int count) {
    Runtime::MSVCRT::_memcpy(opcodes + first, table, count * sizeof(Opcode));
    opcodeCount += count;
}
// !FUNC 0x00438310 END

// !FUNC 0x00438350 BEGIN
/* 438350-438360 00010 */
__declspec(noinline) int CDSScript::ReadI32() {
    int value = *reinterpret_cast<const int*>(bytecode + pc);
    pc += sizeof(int);
    return value;
}
// !FUNC 0x00438350 END

// !FUNC 0x00438360 BEGIN
/* 438360-438371 00011 */
__declspec(noinline) ushort CDSScript::ReadU16() {
    ushort value = *reinterpret_cast<const ushort*>(bytecode + pc);
    pc += sizeof(ushort);
    return value;
}
// !FUNC 0x00438360 END

// !FUNC 0x00438380 BEGIN
/* 438380-438390 00010 */
__declspec(noinline) uchar CDSScript::ReadU8() {
    uint offset = pc++;
    return bytecode[offset];
}
// !FUNC 0x00438380 END

// !FUNC 0x00438390 BEGIN
/* 438390-4383D5 00045 */
void* CDSScript::ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00438390 END

// !FUNC 0x004383e0 BEGIN
/* 4383E0-4383E6 00006 */
uchar* CDSScript::CDSScript_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b82dc);
}
// !FUNC 0x004383e0 END

// !FUNC 0x004383f0 BEGIN
/* 4383F0-4383F8 00008 */
uchar CDSScript::CDSScript_AdjustOffsetDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004383f0 END

// !FUNC 0x00438400 BEGIN
/* 438400-43848F 0008F */
void CDSScript::CDSScript_dtor(void* param_1) { STUB_BODY(); }
// !FUNC 0x00438400 END

// !FUNC 0x00438490 BEGIN
/* 438490-438499 00009 */
int CDSScript::OpIntConst(CDSScript* script) {
    return script->ReadI32();
}
// !FUNC 0x00438490 END

// !FUNC 0x004384c0 BEGIN
/* 4384C0-4384D7 00017 */
__declspec(noinline) int CDSScript::ReadSubExpr() {
    uint opcode = ReadU8();
    return opcodes[opcode](this);
}
// !FUNC 0x004384c0 END

// !FUNC 0x00438c40 BEGIN
/* 438C40-438C61 00021 */
uint CDSScript::CallExport(int param_1, int param_2, void* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00438c40 END

// !FUNC 0x00438c90 BEGIN
/* 438C90-438CAE 0001E */
void* CDSScript::CDSScript_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00438c90 END

