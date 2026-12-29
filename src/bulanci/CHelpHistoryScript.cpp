#include "CHelpHistoryScript.h"
#include "CDSScript.h"
#include "CStaticText.h"
#include "CDSBitmap.h"
#include <malloc.h>

// !FUNC 0x004215c0 BEGIN
int CHelpHistoryScript::HhPassFirstSubExpr(CDSScript* script) {
    int result = script->ReadSubExpr();
    script->ReadSubExpr();
    return result;
}
// !FUNC 0x004215c0 END

// !FUNC 0x00421750 BEGIN
int CHelpHistoryScript::HhSetStaticTextStyleAttrs(CDSScript* script) {
    CStaticText* text = reinterpret_cast<CStaticText*>(script->ReadSubExpr());
    uchar colorCount = script->ReadU8();
    uint* colors = static_cast<uint*>(_alloca(colorCount * sizeof(uint)));
    for (uchar i = 0; i < colorCount;) {
        uint* color = &colors[i++];
        *color = script->ReadSubExpr();
    }
    text->CStaticText_SetStyle(colors, colorCount);
    return reinterpret_cast<int>(text);
}
// !FUNC 0x00421750 END

// !FUNC 0x00422810 BEGIN
int CHelpHistoryScript::HhSetByteFieldAt0x18(CDSScript* script) {
    CDSBitmap* bitmap = reinterpret_cast<CDSBitmap*>(script->ReadSubExpr());
    IDSImage* image = bitmap->GetImage();
    image->opacity = static_cast<uchar>(script->ReadSubExpr());
    return reinterpret_cast<int>(bitmap);
}
// !FUNC 0x00422810 END

