#include "CHelpHistoryScript.h"
#include "CDSScript.h"
#include "CStaticText.h"
#include "CDSBitmap.h"
#include <malloc.h>

int CHelpHistoryScript::HhPassFirstSubExpr(CDSScript* script) {
    int result = script->ReadSubExpr();
    script->ReadSubExpr();
    return result;
}

int CHelpHistoryScript::HhSetStaticTextStyleAttrs(CDSScript* script) {
    CStaticText* text = script->ReadPointer<CStaticText>();
    uchar colorCount = script->ReadU8();
    uint* colors = static_cast<uint*>(_alloca(colorCount * sizeof(uint)));
    for (uchar i = 0; i < colorCount;) {
        uint* color = &colors[i++];
        *color = script->ReadSubExpr();
    }
    text->CStaticText_SetStyle(colors, colorCount);
    return CDSScript::ScriptValue(text);
}

int CHelpHistoryScript::HhSetByteFieldAt0x18(CDSScript* script) {
    CDSBitmap* bitmap = script->ReadPointer<CDSBitmap>();
    IDSImage* image = bitmap->GetImage();
    image->opacity = static_cast<uchar>(script->ReadSubExpr());
    return CDSScript::ScriptValue(bitmap);
}
