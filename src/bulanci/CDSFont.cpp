#include "CDSFont.h"

// !PROLOGUE BEGIN
#include "IDSStream.h"
#include "ViewRect.h"
#include "CDSMemoryException.h"

struct TextLine {
    int start;
    int end;
    int width;
    int alignment;
};

static inline void PositionGlyph(ViewRect& area, int x, int y) {
    area.bottomRight.Set(area.bottomRight.x + (x - area.topLeft.x),
                         area.bottomRight.y + (y - area.topLeft.y));
    area.topLeft.Set(x, y);
}
// !PROLOGUE END

// !FUNC 0x0047d590 BEGIN
/* 47D590-47D5B2 00022 */
ClassRegEntry fontClass(0x36, &imageClass, CDSFont::CreateObject);
// !FUNC 0x0047d590 END

// !FUNC 0x0047eb60 BEGIN
/* 47EB60-47EB61 00001 */
// Compiler-generated exit callback for fontClass.
// !FUNC 0x0047eb60 END

// !FUNC 0x00437510 BEGIN
/* 437510-437516 00006 */
char** CDSFont::GetObjectClassTable() {
    return reinterpret_cast<char**>(&fontClass);
}
// !FUNC 0x00437510 END

// !FUNC 0x00437560 BEGIN
/* 437560-4375B9 00059 */
void* CDSFont::CreateObject() {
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
    if (style && (*style & TextStyle::Monospace))
        return glyphs['W'].width;
    uchar width = glyphs[ch].width;
    if (width)
        return width;
    return defaultWidth / 4;
}
// !FUNC 0x00437330 END

// !FUNC 0x00437370 BEGIN
/* 437370-43743F 000CF */
void CDSFont::DrawChar(uchar ch, IDSImage* target, int* x, int y, TextStyle* style, const uint* options) {
    const Glyph& glyph = glyphs[ch];
    if (glyph.width) {
        ViewRect source;
        source.topLeft.x = glyph.x;
        source.topLeft.y = glyph.top;
        source.bottomRight.x = source.topLeft.x + glyph.width;
        source.bottomRight.y = glyph.bottom;

        int left = *x;
        if (style->flags & TextStyle::Monospace)
            left += (glyphs['W'].width - glyph.width) / 2;
        ViewRect destination(source);
        PositionGlyph(destination, left, glyph.top + y);
        target->BlitDispatch(reinterpret_cast<const RECT*>(&destination), this,
                             reinterpret_cast<const RECT*>(&source), options);
    }
    *x += GetCharWidth(ch, reinterpret_cast<uchar*>(style)) + style->charSpacing;
}
// !FUNC 0x00437370 END

// !FUNC 0x004375e0 BEGIN
/* 4375E0-437AF3 00513 */
void CDSFont::LayOutAndRender(const wchar_t* text, RECT* bounds, IDSImage* surface, uint* flags) {
    TextStyle& style = *reinterpret_cast<TextStyle*>(flags);
    CDsFontNarrowConversion narrow(text);
    char* const& encoded = narrow.text;
    if (encoded) {
        TextLine lines[4096];
        bool newLine = true;
        int lineCount = 0;
        int maxWidth = 0;
        int index = 0;
        int width;
        int alignment;
        uchar ch;
        do {
            if (newLine) {
                lines[lineCount].start = index;
                newLine = false;
                alignment = 0;
                width = 0;
            }
            ch = encoded[index];
            switch (ch) {
            case 0:
            case '\n':
                newLine = true;
                lines[lineCount].end = index;
                lines[lineCount].alignment = alignment;
                if (width)
                    width -= style.charSpacing;
                lines[lineCount].width = width;
                if (width > maxWidth)
                    maxWidth = width;
                // The original checks the capacity after recording the line.
                ++lineCount;
                if (lineCount > sizeof(lines) / sizeof(lines[0]))
                    CDSMemoryException::ThrowBadAlloc(lineCount * sizeof(TextLine));
                break;
            case 1:
                alignment = 1;
                break;
            case 2:
                alignment = 2;
                break;
            case '\t':
                width += (GetCharWidth(' ', reinterpret_cast<uchar*>(flags)) + style.charSpacing) * 4;
                break;
            default:
                width += GetCharWidth(ch, reinterpret_cast<uchar*>(flags)) + style.charSpacing;
            }
            ++index;
        } while (ch);

        int height = (lineHeight + style.lineSpacing) * lineCount - style.lineSpacing;
        if (style.flags & TextStyle::Fit) {
            switch (style.flags & TextStyle::Vertical) {
            case 0:
                bounds->bottom = bounds->top + height;
                break;
            case 4:
                bounds->top -= (bounds->top - bounds->bottom + height) / 2;
                bounds->bottom = bounds->top + height;
                break;
            case 8:
                bounds->top = bounds->bottom - height;
                break;
            }
            switch (style.flags & TextStyle::Horizontal) {
            case 0:
                bounds->right = bounds->left + maxWidth;
                break;
            case 1:
                bounds->left -= (bounds->left - bounds->right + maxWidth) / 2;
                bounds->right = bounds->left + maxWidth;
                break;
            case 2:
                bounds->left = bounds->right - maxWidth;
                break;
            }
        }

        if (surface) {
            int y, startX;
            switch (style.flags & TextStyle::Vertical) {
            case 0: y = bounds->top; break;
            case 4: y = bounds->top + (bounds->bottom - bounds->top - height) / 2; break;
            case 8: y = bounds->bottom - height; break;
            }
            switch (style.flags & TextStyle::Horizontal) {
            case 0: startX = bounds->left; break;
            case 1: startX = bounds->left + (bounds->right - bounds->left - maxWidth) / 2; break;
            case 2: startX = bounds->right - maxWidth; break;
            }

            CDSRect saved = surface->clip;
            CDSRect clip(saved.left, saved.top, saved.right, saved.bottom);
            clip.Intersect(*bounds);
            surface->ResetClip();
            surface->clip.Intersect(clip);

            uint options[5];
            options[4] = reinterpret_cast<uint>(style.colors);
            options[0] = 9;
            options[2] = 0;
            if (style.color != ~0u) {
                options[0] |= 4;
                options[1] = style.color;
            }

            for (int line = 0; line < lineCount; ++line) {
                TextLine& current = lines[line];
                int x;
                switch (current.alignment) {
                case 0: x = startX; break;
                case 1: x = startX + (maxWidth - current.width) / 2; break;
                case 2: x = startX - current.width + maxWidth; break;
                }
                int end = current.end;
                for (int i = current.start; i < end; ++i) {
                    char c = encoded[i];
                    switch (c) {
                    case 0:
                    case 1:
                    case 2:
                    case '\n':
                        break;
                    case '\t':
                        for (int tab = 0; tab < 4; ++tab)
                            DrawChar(' ', surface, &x, y, &style, options);
                        break;
                    default:
                        DrawChar(c, surface, &x, y, &style, options);
                    }
                }
                y += lineHeight + style.lineSpacing;
            }
            surface->ResetClip();
            surface->clip.Intersect(saved);
        }
    }
}
// !FUNC 0x004375e0 END
