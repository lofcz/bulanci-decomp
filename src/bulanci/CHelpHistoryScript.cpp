#include "CHelpHistoryScript.h"
#include "CDSScript.h"

// !FUNC 0x004215c0 BEGIN
/* 4215C0-4215DB 0001B */
int CHelpHistoryScript::HhPassFirstSubExpr(CDSScript* script) {
    int first = script->ReadSubExpr();
    script->ReadSubExpr();
    return first;
}
// !FUNC 0x004215c0 END

// !FUNC 0x00421750 BEGIN
/* 421750-4217DC 0008C */
CStaticText* CHelpHistoryScript::HhSetStaticTextStyleAttrs(CDSScript* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00421750 END


// !FUNC 0x00422810 BEGIN
/* 422810-422833 00023 */
int CHelpHistoryScript::HhSetByteFieldAt0x18(CDSScript* script) {
    int object = script->ReadSubExpr();
    uchar* state = *reinterpret_cast<uchar**>(object + 0x74);
    state[0x18] = static_cast<uchar>(script->ReadSubExpr());
    return object;
}
// !FUNC 0x00422810 END

