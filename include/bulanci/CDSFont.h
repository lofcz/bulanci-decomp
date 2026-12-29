#ifndef _C_D_S_FONT
#define _C_D_S_FONT

#include "CDSImage.h"

extern ClassRegEntry fontClass;

class CDSFont : public CDSImage {
public:
#pragma pack(push, 1)
	struct Glyph {
		ushort x;
		uchar width, top, bottom;
	};
#pragma pack(pop)
	struct TextStyle {
		enum { Horizontal = 3, Vertical = 12, Fit = 0x10, Monospace = 0x20 };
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
	Glyph glyphs[256];
	int defaultWidth, lineHeight;

	CDSFont() : defaultWidth(0), lineHeight(0) {}

	// !DECL 0x00437560 BEGIN
	/* 437560 */ static void* CreateObject();
	// !DECL 0x00437560 END

	// !DECL 0x00437510 BEGIN
	/* 437510 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00437510 END

	// !DECL 0x004372b0 BEGIN
	/* 4372B0 */ virtual void Deserialize(IDSStream* stream);
	// !DECL 0x004372b0 END
	// !DECL 0x004372f0 BEGIN
	/* 4372F0 */ virtual void Serialize(IDSStream* stream);
	// !DECL 0x004372f0 END
	// !DECL 0x00437330 BEGIN
	/* 437330 */ uint GetCharWidth(uchar ch, uchar* style);
	// !DECL 0x00437330 END
	// !DECL 0x00437370 BEGIN
	/* 437370 */ void DrawChar(uchar ch, IDSImage* target, int* x, int y, TextStyle* style, const uint* options);
	// !DECL 0x00437370 END
	// !DECL 0x004375e0 BEGIN
	/* 4375E0 */ void LayOutAndRender(const wchar_t* text, RECT* bounds, IDSImage* surface, uint* flags);
	// !DECL 0x004375e0 END
};

STATIC_ASSERT(sizeof(CDSFont::Glyph) == 5);
STATIC_ASSERT(sizeof(CDSFont::TextStyle) == 20);
STATIC_ASSERT(sizeof(CDSFont) == 0x568);

#endif
