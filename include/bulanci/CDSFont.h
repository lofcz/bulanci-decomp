#ifndef BULANCI_CDSFONT_H
#define BULANCI_CDSFONT_H

#include "CDSImage.h"

extern ClassRegEntry fontClass;

class CDSFont : public CDSImage {
public:
    enum { ClassId = 0x36, GlyphCount = 256, TabSize = 4, MaxLines = 4096 };

#pragma pack(push, 1)
    struct Glyph {
        ushort x;
        uchar width, top, bottom;
    };
#pragma pack(pop)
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
    Glyph glyphs[GlyphCount];
    int defaultWidth, lineHeight;

    CDSFont() : defaultWidth(0), lineHeight(0) {}

    // !DECL 0x00437560 BEGIN
    static void* CreateObject();
    // !DECL 0x00437560 END

    // !DECL 0x00437510 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00437510 END

    // !DECL 0x004372b0 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x004372b0 END
    // !DECL 0x004372f0 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x004372f0 END
    // !DECL 0x00437330 BEGIN
    uint GetCharWidth(uchar ch, uchar* flags);
    // !DECL 0x00437330 END
    // !DECL 0x00437370 BEGIN
    void DrawChar(uchar ch, IDSImage* target, int* x, int y, TextStyle* style, const uint* options);
    // !DECL 0x00437370 END
    // !DECL 0x004375e0 BEGIN
    void LayOutAndRender(const wchar_t* text, RECT* bounds, IDSImage* surface, uint* flags);
    // !DECL 0x004375e0 END
    uint GetCharWidth(uchar ch, TextStyle& style) {
        return GetCharWidth(ch, reinterpret_cast<uchar*>(&style.flags));
    }
    void LayOutAndRender(const wchar_t* text, RECT* bounds, IDSImage* surface, TextStyle& style) {
        LayOutAndRender(text, bounds, surface, &style.flags);
    }
};

STATIC_ASSERT(sizeof(CDSFont::Glyph) == 5);
STATIC_ASSERT(sizeof(CDSFont::TextStyle) == 20);
STATIC_ASSERT(sizeof(CDSFont) == 0x568);

#endif
