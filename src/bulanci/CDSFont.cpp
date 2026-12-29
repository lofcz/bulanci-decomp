#include "CDSFont.h"

// !PROLOGUE BEGIN
#include "IDSStream.h"
#include <stddef.h>

extern const void* const fontVtable_00487620[];
extern const void* const fontRasterVtable_0048760c[];
extern const void* const fontReferencedVtable_004875f8[];
extern const void* const fontStreamVtable_004875dc[];
extern const void* const fontResourceVtable_004875c4[];

CDSFont::CDSFont() {
    CDSImage_InitDefaults();
    vtable = fontVtable_00487620;
    raster.vtable = fontRasterVtable_0048760c;
    referencedVtable = fontReferencedVtable_004875f8;
    streamHost.vtable = fontStreamVtable_004875dc;
    resourceVtable = fontResourceVtable_004875c4;
    defaultWidth = 0;
    lineHeight = 0;
}
// !PROLOGUE END

// !FUNC 0x00437510 BEGIN
/* 437510-437516 00006 */
uchar* CDSFont::CDSFont_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b82b4);
}
// !FUNC 0x00437510 END

// !FUNC 0x00437560 BEGIN
/* 437560-4375B9 00059 */
CDSFont* CDSFont::CreateObject() {
    return new CDSFont;
}
// !FUNC 0x00437560 END

// !FUNC 0x004372b0 BEGIN
/* 4372B0-4372E7 00037 */
void CDSFont::StreamHost::Read(IDSStream* stream) {
    CDSFont* font = reinterpret_cast<CDSFont*>(reinterpret_cast<uchar*>(this) - offsetof(CDSFont, streamHost));
    CDSImage_Load(stream);
    stream->ReadBytes(&font->defaultWidth, sizeof(font->defaultWidth) + sizeof(font->lineHeight));
    stream->ReadBytes(font->glyphs, sizeof(font->glyphs));
}
// !FUNC 0x004372b0 END

// !FUNC 0x004372f0 BEGIN
/* 4372F0-437327 00037 */
void CDSFont::StreamHost::Write(IDSStream* stream) {
    CDSFont* font = reinterpret_cast<CDSFont*>(reinterpret_cast<uchar*>(this) - offsetof(CDSFont, streamHost));
    CDSImage_Save(stream);
    stream->WriteBytes(&font->defaultWidth, sizeof(font->defaultWidth) + sizeof(font->lineHeight));
    stream->WriteBytes(font->glyphs, sizeof(font->glyphs));
}
// !FUNC 0x004372f0 END

// !FUNC 0x00437330 BEGIN
/* 437330-43736F 0003F */
uint CDSFont::GetCharWidth(uchar ch, uchar* style) {
    if (style && (*style & 0x20))
        return glyphs['W'].width;
    uchar width = glyphs[ch].width;
    if (width)
        return width;
    return defaultWidth / 4;
}
// !FUNC 0x00437330 END

// !FUNC 0x00437370 BEGIN
/* 437370-43743F 000CF */
uchar CDSFont::DrawChar(uchar param_1, CPoemScroller* param_2, int* param_3, int param_4, uchar* param_5, uint* param_6) { STUB_BODY(); return 0; }
// !FUNC 0x00437370 END

