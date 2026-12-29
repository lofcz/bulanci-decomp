#include "CDSFont.h"

// !PROLOGUE BEGIN
#include "IDSStream.h"
#include "ViewRect.h"

static inline void PositionGlyph(ViewRect& area, int x, int y) {
    area.bottomRight.Set(area.bottomRight.x + (x - area.topLeft.x),
                         area.bottomRight.y + (y - area.topLeft.y));
    area.topLeft.Set(x, y);
}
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
void CDSFont::DrawChar(uchar ch, IDSImage* target, int* x, int y, uint* style, const uint* options) {
    const Glyph& glyph = glyphs[ch];
    if (glyph.width) {
        ViewRect source;
        source.topLeft.x = glyph.x;
        source.topLeft.y = glyph.top;
        source.bottomRight.x = source.topLeft.x + glyph.width;
        source.bottomRight.y = glyph.bottom;

        int left = *x;
        if (*style & 0x20)
            left += (glyphs['W'].width - glyph.width) / 2;
        ViewRect destination(source);
        PositionGlyph(destination, left, glyph.top + y);
        target->BlitDispatch(reinterpret_cast<const RECT*>(&destination), this,
                             reinterpret_cast<const RECT*>(&source), options);
    }
    *x += GetCharWidth(ch, reinterpret_cast<uchar*>(style)) + style[1];
}
// !FUNC 0x00437370 END

// !FUNC 0x004375e0 BEGIN
/* 4375E0-437ABA 004DA */
void CDSFont::LayOutAndRender(const wchar_t* text, RECT* bounds, IDSImage* surface, uint* flags) { STUB_BODY(); }
// !FUNC 0x004375e0 END
