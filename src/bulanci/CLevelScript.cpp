#include "CLevelScript.h"

// !PROLOGUE BEGIN
namespace {
// 0x416a70 binds the game to the level script. Dispatch passes the script
// itself, the same base that ReadSubExpr uses for the opcode table.
struct LevelGame {
    uchar reserved[0x36];
    uchar isClient;
    uchar reserved37[0x1dc - 0x37];
    CDSDirectPlay* session;
};

const LevelGame* levelGame(CDSScript* script) {
    return *reinterpret_cast<LevelGame**>(reinterpret_cast<uchar*>(script) + 0x45c);
}
}
// !PROLOGUE END

// !FUNC 0x00416a90 BEGIN
/* 416A90-416AA7 00017 */
uchar CLevelScript::CLevelScriptTimer_FireOnTimer(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416a90 END

// !FUNC 0x004185c0 BEGIN
/* 4185C0-418674 000B4 */
void* CLevelScript::ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004185c0 END

// !FUNC 0x00418680 BEGIN
/* 418680-418686 00006 */
uchar* CLevelScript::CLevelScript_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b3488);
}
// !FUNC 0x00418680 END

// !FUNC 0x00418690 BEGIN
/* 418690-41869B 0000B */
uchar CLevelScript::CLevelScript_ScalarDeletingDtor_thunk_Sub438(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418690 END

// !FUNC 0x004186a0 BEGIN
/* 4186A0-4186AB 0000B */
uchar CLevelScript::CLevelScript_ScalarDeletingDtor_thunk_Sub440(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004186a0 END

// !FUNC 0x004186b0 BEGIN
/* 4186B0-4186B8 00008 */
uchar CLevelScript::CLevelScript_ScalarDeletingDtor_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004186b0 END

// !FUNC 0x004186c0 BEGIN
/* 4186C0-4186CB 0000B */
uchar CLevelScript::CLevelScript_CDSChain_AdjustThisOffset_thunk_Sub42c(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004186c0 END

// !FUNC 0x004186d0 BEGIN
/* 4186D0-4186DB 0000B */
uchar CLevelScript::CLevelScript_ScalarDeletingDtor_thunk_Sub430(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004186d0 END

// !FUNC 0x004186e0 BEGIN
/* 4186E0-4186EB 0000B */
uchar CLevelScript::CLevelScript_CDSChain_AdjustThisOffset_thunk_Sub43c(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004186e0 END

// !FUNC 0x004186f0 BEGIN
/* 4186F0-41876D 0007D */
uchar CLevelScript::CLevelScript_dtor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004186f0 END

// !FUNC 0x00418be0 BEGIN
/* 418BE0-418BEB 0000B */
uchar CLevelScript::CLevelScript_ReleaseNestedRefcount_thunk_Sub440(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418be0 END

// !FUNC 0x00418bf0 BEGIN
/* 418BF0-418BFB 0000B */
uchar CLevelScript::CLevelScript_ReleaseNestedRefcount_thunk_Sub430(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418bf0 END

// !FUNC 0x0041a450 BEGIN
/* 41A450-41A46E 0001E */
void* CLevelScript::CLevelScript_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041a450 END

// !FUNC 0x004216c0 BEGIN
/* 4216C0-4216EF 0002F */
uchar CLevelScript::CLevelScript_ReleaseNestedRefcount(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004216c0 END

// !FUNC 0x00421810 BEGIN
/* 421810-42181B 0000B */
uchar CLevelScript::CLevelScript_ReleaseChild_thunk_Sub438(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00421810 END

// !FUNC 0x00421820 BEGIN
/* 421820-421828 00008 */
uchar CLevelScript::CLevelScript_ReleaseChild(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00421820 END

// !FUNC 0x00422770 BEGIN
/* 422770-42277B 0000B */
uchar CLevelScript::CDSChain_AdjustThisOffset_ThisMinus434(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00422770 END

// !FUNC 0x00438e40 BEGIN
/* 438E40-438F10 000D0 */
uchar CLevelScript::CLevelScript_Serialize(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00438e40 END

// !FUNC 0x00416ab0 BEGIN
/* 416AB0-416AD3 00023 */
int CLevelScript::CLevelScriptOpExt_SetActive(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416ab0 END

// !FUNC 0x00416ae0 BEGIN
/* 416AE0-416B07 00027 */
uchar CLevelScript::CLevelScriptOpExt_SetInsertMode(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416ae0 END

// !FUNC 0x00416b10 BEGIN
/* 416B10-416B2B 0001B */
int* CLevelScript::CLevelScriptOpExt_HideView(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416b10 END

// !FUNC 0x00416b30 BEGIN
/* 416B30-416B4B 0001B */
int* CLevelScript::CLevelScriptOpExt_ShowView(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416b30 END

// !FUNC 0x00416b50 BEGIN
/* 416B50-416B6A 0001A */
uchar CLevelScript::CLevelScriptOpExt_GetSlot(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416b50 END

// !FUNC 0x00416b70 BEGIN
/* 416B70-416BA5 00035 */
int CLevelScript::CLevelScriptOpExt_SetAnim(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416b70 END

// !FUNC 0x00416bb0 BEGIN
/* 416BB0-416BCB 0001B */
int CLevelScript::CLevelScriptOpExt_AnimResume(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416bb0 END

// !FUNC 0x00416bd0 BEGIN
/* 416BD0-416BF7 00027 */
int CLevelScript::CLevelScriptOpExt_SetAnimFrame(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416bd0 END

// !FUNC 0x00416c00 BEGIN
/* 416C00-416C35 00035 */
uint CLevelScript::CLevelScriptOpExt_RegisterTimer(CLevelScriptCtx* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416c00 END

// !FUNC 0x00416c40 BEGIN
/* 416C40-416C62 00022 */
uint CLevelScript::CLevelScriptOpExt_TimerStop(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416c40 END

// !FUNC 0x00416c70 BEGIN
/* 416C70-416C90 00020 */
uint CLevelScript::CLevelScriptOpExt_TimerStart(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416c70 END

// !FUNC 0x00416c90 BEGIN
/* 416C90-416CAC 0001C */
uint CLevelScript::CLevelScriptOpExt_TimerRelease(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416c90 END

// !FUNC 0x00416cb0 BEGIN
/* 416CB0-416CD8 00028 */
uint CLevelScript::CLevelScriptOpExt_TimerSetData(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416cb0 END

// !FUNC 0x00416d30 BEGIN
/* 416D30-416D43 00013 */
int CLevelScript::CLevelScriptOpExt_IsServer(CDSScript* script) {
    return !levelGame(script)->isClient;
}
// !FUNC 0x00416d30 END

// !FUNC 0x00416d50 BEGIN
/* 416D50-416D70 00020 */
int* CLevelScript::CLevelScriptOpExt_StrmSend(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416d50 END

// !FUNC 0x00416d70 BEGIN
/* 416D70-416D90 00020 */
int* CLevelScript::CLevelScriptOpExt_SetCommStrm(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416d70 END

// !FUNC 0x00416d90 BEGIN
/* 416D90-416DB4 00024 */
int CLevelScript::CLevelScriptOpExt_IsNet(CDSScript* script) {
    const LevelGame* game = levelGame(script);
    if (game->session)
        return game->isClient ? 2 : 1;
    return 0;
}
// !FUNC 0x00416d90 END

// !FUNC 0x00416dc0 BEGIN
/* 416DC0-416DF0 00030 */
int CLevelScript::CLevelScriptOpExt_PlayAnim(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416dc0 END

// !FUNC 0x00416df0 BEGIN
/* 416DF0-416E3A 0004A */
uint* CLevelScript::CLevelScriptOpExt_SeekAnim(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416df0 END

// !FUNC 0x00416e40 BEGIN
/* 416E40-416E80 00040 */
CDSCollection* CLevelScript::CLevelScriptOpExt_CollResize(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416e40 END

// !FUNC 0x00416e80 BEGIN
/* 416E80-416ED3 00053 */
void* CLevelScript::CLevelScriptOpExt_CollRemove(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416e80 END

// !FUNC 0x00416ee0 BEGIN
/* 416EE0-416EF9 00019 */
uint CLevelScript::CLevelScriptOpExt_FreeObject(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416ee0 END

// !FUNC 0x00416f00 BEGIN
/* 416F00-416F23 00023 */
int CLevelScript::CLevelScriptOpExt_EnableFireThrough(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416f00 END

// !FUNC 0x00418770 BEGIN
/* 418770-418798 00028 */
int CLevelScript::CLevelScriptOpExt_BindToSlot(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418770 END

// !FUNC 0x004187a0 BEGIN
/* 4187A0-4187F9 00059 */
int CLevelScript::CLevelScriptOpExt_SetObstacleBounds(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004187a0 END

// !FUNC 0x00418800 BEGIN
/* 418800-4188A1 000A1 */
CObstacle* CLevelScript::CLevelScriptOpExt_CreateObstacle(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418800 END

// !FUNC 0x004188b0 BEGIN
/* 4188B0-4188D4 00024 */
void* CLevelScript::CLevelScriptOpExt_ResortDepth(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004188b0 END

// !FUNC 0x004188e0 BEGIN
/* 4188E0-418913 00033 */
CBulanek* CLevelScript::CLevelScriptOpExt_TranslateTo(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004188e0 END

// !FUNC 0x00418920 BEGIN
/* 418920-418942 00022 */
uint CLevelScript::CLevelScriptOpExt_EvalSeq3(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418920 END

// !FUNC 0x00418950 BEGIN
/* 418950-418980 00030 */
uint CLevelScript::CLevelScriptOpExt_SpawnAtView(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418950 END

// !FUNC 0x00418980 BEGIN
/* 418980-4189A8 00028 */
int CLevelScript::CLevelScriptOpExt_SetAnimDirection(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418980 END

// !FUNC 0x004189b0 BEGIN
/* 4189B0-4189DE 0002E */
uint CLevelScript::CLevelScriptOpExt_MapSet(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004189b0 END

// !FUNC 0x004189e0 BEGIN
/* 4189E0-4189FD 0001D */
uint CLevelScript::CLevelScriptOpExt_MapGet(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004189e0 END

// !FUNC 0x00418a00 BEGIN
/* 418A00-418A48 00048 */
bool CLevelScript::CLevelScriptOpExt_IsViewKind(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418a00 END

// !FUNC 0x00418a50 BEGIN
/* 418A50-418A81 00031 */
uint* CLevelScript::CLevelScriptOpExt_NewCollection() { STUB_BODY(); return 0; }
// !FUNC 0x00418a50 END

// !FUNC 0x00418a90 BEGIN
/* 418A90-418AA2 00012 */
uint CLevelScript::CLevelScriptOpExt_GetField0C(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418a90 END

// !FUNC 0x00418ab0 BEGIN
/* 418AB0-418AD8 00028 */
uint CLevelScript::CLevelScriptOpExt_ArrayGet(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418ab0 END

// !FUNC 0x00418ae0 BEGIN
/* 418AE0-418B16 00036 */
int CLevelScript::CLevelScriptOpExt_ArraySet(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418ae0 END

// !FUNC 0x00418b20 BEGIN
/* 418B20-418B60 00040 */
void* CLevelScript::CLevelScriptOpExt_CollInsert(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418b20 END

// !FUNC 0x00418b60 BEGIN
/* 418B60-418BBC 0005C */
uchar CLevelScript::CLevelScriptOpExt_GetImage(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418b60 END

// !FUNC 0x0041a470 BEGIN
/* 41A470-41A493 00023 */
void* CLevelScript::CLevelScriptOpExt_SetOrderAxis(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041a470 END

// !FUNC 0x0041a4a0 BEGIN
/* 41A4A0-41A4C5 00025 */
void* CLevelScript::CLevelScriptOpExt_InsertView(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041a4a0 END

// !FUNC 0x0041a4d0 BEGIN
/* 41A4D0-41A50D 0003D */
int* CLevelScript::CLevelScriptOpExt_RemoveView(CLevelScriptCtx* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041a4d0 END

// !FUNC 0x0041bb00 BEGIN
/* 41BB00-41BB28 00028 */
uint CLevelScript::CLevelScriptOpExt_SetMusic(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041bb00 END

// !FUNC 0x0041bb30 BEGIN
/* 41BB30-41BB75 00045 */
uint CLevelScript::CLevelScriptOpExt_DefineDangerZone(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041bb30 END

// !FUNC 0x0041bb80 BEGIN
/* 41BB80-41BBD2 00052 */
uint CLevelScript::CLevelScriptOpExt_DefineTraceArea(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041bb80 END


// !FUNC 0x0041d820 BEGIN
/* 41D820-41D8E9 000C9 */
CGameView* CLevelScript::CLevelScriptOpExt_CreateImage(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041d820 END

// !FUNC 0x0041d8f0 BEGIN
/* 41D8F0-41D988 00098 */
uint CLevelScript::CLevelScriptOpExt_LoadPreface(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041d8f0 END

// !FUNC 0x0041d990 BEGIN
/* 41D990-41DA42 000B2 */
int CLevelScript::CLevelScriptOpExt_SetViewImage(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041d990 END

// !FUNC 0x0041da50 BEGIN
/* 41DA50-41DADE 0008E */
uchar CLevelScript::CLevelScriptOpExt_CreateMine(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041da50 END

// !FUNC 0x0041e3e0 BEGIN
/* 41E3E0-41E42D 0004D */
uint CLevelScript::CLevelScriptOpExt_KillObject(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041e3e0 END

// !FUNC 0x0041e430 BEGIN
/* 41E430-41E4A9 00079 */
uint CLevelScript::CLevelScriptOpExt_TeleportPlayerTo(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041e430 END

// !FUNC 0x0041f610 BEGIN
/* 41F610-41F694 00084 */
uint CLevelScript::CLevelScriptOpExt_SpawnEnemyAt(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041f610 END

// !FUNC 0x0041f6a0 BEGIN
/* 41F6A0-41F72E 0008E */
uint CLevelScript::CLevelScriptOpExt_SpawnOpponentEx(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041f6a0 END

// !FUNC 0x0041f730 BEGIN
/* 41F730-41F770 00040 */
uint CLevelScript::CLevelScriptOpExt_InsertOpponent(CLevelScriptCtx* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041f730 END

// !FUNC 0x00420610 BEGIN
/* 420610-420622 00012 */
uint CLevelScript::CLevelScriptOpExt_InsertBulanci(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00420610 END

// !FUNC 0x00420630 BEGIN
/* 420630-420642 00012 */
uint CLevelScript::CLevelScriptOpExt_InsertVampires(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00420630 END

