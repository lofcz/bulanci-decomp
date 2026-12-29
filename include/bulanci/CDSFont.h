#pragma once

#include "CDSImage.h"

class CDSFont : public CDSImage {
public:
    enum { ClassId = 0x36, GlyphCount = 256, TabSize = 4, MaxLines = 4096 };
    static ClassRegEntry classInfo;

#pragma pack(push, 1)
    struct Glyph {
        ushort x;
        uchar width, top, bottom;
    };
#pragma pack(pop)

    struct Metrics {
        int maxGlyphWidth;
        int lineHeight;

        Metrics() : maxGlyphWidth(0), lineHeight(0) {}
    };

    struct TextStyle {
        enum {
            Left = 0, Center = 1, Right = 2, Horizontal = 3,
            Top = 0, Middle = 4, Bottom = 8, Vertical = 12,
            Fit = 0x10, Monospace = 0x20
        };
        static const uint UseGlyphColors = ~0u;
        uint flags;
        int charSpacing;
        int lineSpacing;
        uint* colors;
        uint color;

        TextStyle() : charSpacing(0), lineSpacing(0) {}
        void SetSpacing(int characters, int lines) {
            charSpacing = characters;
            lineSpacing = lines;
        }
    };

private:
    Glyph glyphs[GlyphCount];
    Metrics metrics;

public:
    static void* CreateObject();

    virtual ClassRegEntry* GetObjectClassTable();

    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
    int GetLineHeight() const { return metrics.lineHeight; }
    uint GetCharWidth(uchar ch, const TextStyle* style);
    void DrawChar(uchar ch, IDSImage* target, int* x, int y, TextStyle* style, const BlitOptions* options);
    void LayOutAndRender(const wchar_t* text, RECT* bounds, IDSImage* surface, TextStyle& style);
    uint GetCharWidth(uchar ch, const TextStyle& style) { return GetCharWidth(ch, &style); }
};

C_ASSERT(sizeof(CDSFont::Glyph) == 5);
C_ASSERT(sizeof(CDSFont::Metrics) == 8);
C_ASSERT(sizeof(CDSFont::TextStyle) == 20);
C_ASSERT(sizeof(CDSFont) == 0x568);
