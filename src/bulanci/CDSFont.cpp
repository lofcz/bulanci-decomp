#include "CDSFont.h"
#include "IDSStream.h"
#include "ViewRect.h"
#include "CDSMemoryException.h"

struct TextLine {
    int start;
    int end;
    int width;
    int alignment;
};

ClassRegEntry CDSFont::classInfo(ClassId, &CDSImage::classInfo, CreateObject);

ClassRegEntry* CDSFont::GetObjectClassTable() {
    return &classInfo;
}

void* CDSFont::CreateObject() {
    return new CDSFont;
}

void CDSFont::Deserialize(IDSStream* stream) {
    CDSImage::Deserialize(stream);
    stream->ReadBytes(&defaultWidth, sizeof(defaultWidth) + sizeof(lineHeight));
    stream->ReadBytes(glyphs, sizeof(glyphs));
}

void CDSFont::Serialize(IDSStream* stream) {
    CDSImage::Serialize(stream);
    stream->WriteBytes(&defaultWidth, sizeof(defaultWidth) + sizeof(lineHeight));
    stream->WriteBytes(glyphs, sizeof(glyphs));
}

uint CDSFont::GetCharWidth(uchar ch, const TextStyle* style) {
    if (style && (style->flags & TextStyle::Monospace))
        return glyphs['W'].width;
    uchar width = glyphs[ch].width;
    if (width)
        return width;
    return defaultWidth / 4;
}

void CDSFont::DrawChar(uchar ch, IDSImage* target, int* x, int y, TextStyle* style,
                       const BlitOptions* options) {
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
        destination.MoveTo(left, glyph.top + y);
        target->BlitDispatch(destination.AsRect(), this, source.AsRect(), options);
    }
    *x += GetCharWidth(ch, style) + style->charSpacing;
}

void CDSFont::LayOutAndRender(const wchar_t* text, RECT* bounds, IDSImage* surface, TextStyle& style) {
    CDsFontNarrowConversion narrow(text);
    char* const& encoded = narrow.text;
    if (encoded) {
        TextLine lines[MaxLines];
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
                alignment = TextStyle::Left;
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
                ++lineCount;
                if (lineCount > _countof(lines))
                    CDSMemoryException::ThrowBadAlloc(lineCount * sizeof(TextLine));
                break;
            case TextStyle::Center:
                alignment = TextStyle::Center;
                break;
            case TextStyle::Right:
                alignment = TextStyle::Right;
                break;
            case '\t':
                width += (GetCharWidth(' ', style) + style.charSpacing) * TabSize;
                break;
            default:
                width += GetCharWidth(ch, style) + style.charSpacing;
            }
            ++index;
        } while (ch);

        int height = (lineHeight + style.lineSpacing) * lineCount - style.lineSpacing;
        if (style.flags & TextStyle::Fit) {
            switch (style.flags & TextStyle::Vertical) {
            case TextStyle::Top:
                bounds->bottom = bounds->top + height;
                break;
            case TextStyle::Middle:
                bounds->top -= (bounds->top - bounds->bottom + height) / 2;
                bounds->bottom = bounds->top + height;
                break;
            case TextStyle::Bottom:
                bounds->top = bounds->bottom - height;
                break;
            }
            switch (style.flags & TextStyle::Horizontal) {
            case TextStyle::Left:
                bounds->right = bounds->left + maxWidth;
                break;
            case TextStyle::Center:
                bounds->left -= (bounds->left - bounds->right + maxWidth) / 2;
                bounds->right = bounds->left + maxWidth;
                break;
            case TextStyle::Right:
                bounds->left = bounds->right - maxWidth;
                break;
            }
        }

        if (surface) {
            int y, startX;
            switch (style.flags & TextStyle::Vertical) {
            case TextStyle::Top:
                y = bounds->top;
                break;
            case TextStyle::Middle:
                y = bounds->top + (bounds->bottom - bounds->top - height) / 2;
                break;
            case TextStyle::Bottom:
                y = bounds->bottom - height;
                break;
            }
            switch (style.flags & TextStyle::Horizontal) {
            case TextStyle::Left:
                startX = bounds->left;
                break;
            case TextStyle::Center:
                startX = bounds->left + (bounds->right - bounds->left - maxWidth) / 2;
                break;
            case TextStyle::Right:
                startX = bounds->right - maxWidth;
                break;
            }

            CDSRect saved = surface->clip;
            CDSRect clip(saved.left, saved.top, saved.right, saved.bottom);
            clip.Intersect(*bounds);
            surface->SetClip(clip);

            BlitOptions options;
            options.palette = style.colors;
            options.flags = BlitOptions::OverrideKey | BlitOptions::OverridePalette;
            options.colorKey = 0;
            if (style.color != TextStyle::UseGlyphColors) {
                options.flags |= BlitOptions::OverrideOpacity;
                options.opacity = style.color;
            }

            for (int line = 0; line < lineCount; ++line) {
                TextLine& current = lines[line];
                int x;
                switch (current.alignment) {
                case TextStyle::Left:
                    x = startX;
                    break;
                case TextStyle::Center:
                    x = startX + (maxWidth - current.width) / 2;
                    break;
                case TextStyle::Right:
                    x = startX - current.width + maxWidth;
                    break;
                }
                int end = current.end;
                for (int i = current.start; i < end; ++i) {
                    char c = encoded[i];
                    switch (c) {
                    case 0:
                    case TextStyle::Center:
                    case TextStyle::Right:
                    case '\n':
                        break;
                    case '\t':
                        for (int tab = 0; tab < TabSize; ++tab)
                            DrawChar(' ', surface, &x, y, &style, &options);
                        break;
                    default:
                        DrawChar(c, surface, &x, y, &style, &options);
                    }
                }
                y += lineHeight + style.lineSpacing;
            }
            surface->SetClip(saved);
        }
    }
}
