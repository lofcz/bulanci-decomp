#include "CDSFont.h"

// !PROLOGUE BEGIN
#include "IDSStream.h"

CDSFont::CDSFont() : defaultWidth(0), lineHeight(0) {}
// !PROLOGUE END

// !FUNC 0x00437510 BEGIN
/* 437510-437516 00006 */
char** CDSFont::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b82b4);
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
void CDSFont::Deserialize(IDSStream* stream) {
    CDSImage::Deserialize(stream);
    stream->ReadBytes(&defaultWidth, sizeof(defaultWidth) + sizeof(lineHeight));
    stream->ReadBytes(glyphs, sizeof(glyphs));
}
// !FUNC 0x004372b0 END

// !FUNC 0x004372f0 BEGIN
/* 4372F0-437327 00037 */
void CDSFont::Serialize(IDSStream* stream) {
    CDSImage::Serialize(stream);
    stream->WriteBytes(&defaultWidth, sizeof(defaultWidth) + sizeof(lineHeight));
    stream->WriteBytes(glyphs, sizeof(glyphs));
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

// !FUNC 0x004375e0 BEGIN
/* 4375E0-437ABA 004DA */
void CDSFont::LayOutAndRender(const wchar_t* text, RECT* bounds, IDSImage* surface, uint* flags) { STUB_BODY(); }
// !FUNC 0x004375e0 END
