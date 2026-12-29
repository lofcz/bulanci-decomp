#ifndef _C_STATIC_TEXT
#define _C_STATIC_TEXT

#include "CDSView.h"
#include "CBulanci.h"
#include "CDSImage.h"
#include "ViewRect.h"

class CStaticText : public CDSView {
public:
    static const wchar_t* DisplayText(const CDsString& text) {
        return text.Data() ? text.Data() : *reinterpret_cast<const wchar_t* const*>(&PTR_DAT_004ae414);
    }

    struct FontReference {
        CDSObject::VirtualBase* value;
        FontReference() : value(0) {}
        ~FontReference() {
            if (value)
                value->ReleaseObject();
        }
    };

    struct TextStyle {
        TextStyle() : alignment(0), spacing(0) {}
        uint flags;
        int alignment;
        int spacing;
        uint* colors;
        uint color;
    };

private:
    FontReference font;
    TextStyle style;
    CDsString label;
    uint styleColors[4];
    bool customColor;

public:
    CStaticText(ViewRect area, CDsString text, int alignment, int options, uint fontId);
    // !DECL 0x00405370 BEGIN
    void SetLabel(CDsString text);
    // !DECL 0x00405370 END
    // !DECL 0x00406450 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00406450 END
	// !DECL 0x00403040 BEGIN
	/* 403040 */ void CStaticText_SetStyle(uint* colors, int count);
	// !DECL 0x00403040 END
	// !DECL 0x00404910 BEGIN
	/* 404910 */ CStaticText();
	// !DECL 0x00404910 END
	// !DECL 0x00404970 BEGIN
	/* 404970 */ uchar* CStaticText_GetTypeDescriptor();
	// !DECL 0x00404970 END
	// !DECL 0x00404980 BEGIN
	// !DECL 0x00404980 END
	// !DECL 0x00404990 BEGIN
	// !DECL 0x00404990 END
	// !DECL 0x004049a0 BEGIN
	// !DECL 0x004049a0 END
	// !DECL 0x004052e0 BEGIN
	/* 4052E0 */ virtual ~CStaticText();
	// !DECL 0x004052e0 END
	// !DECL 0x004054d0 BEGIN
	/* 4054D0 */ virtual void Render();
	// !DECL 0x004054d0 END
	// !DECL 0x004064c0 BEGIN
	// !DECL 0x004064c0 END
	// !DECL 0x00406a50 BEGIN
	/* 406A50 */ CStaticText(CDSImage::Point origin, CDsString text, uint alignment, uint fontId);
	// !DECL 0x00406a50 END
	// !DECL 0x00406ba0 BEGIN
	/* 406BA0 */ void* CStaticText_BuildAt(uint param_1, uint param_2, int param_3, uint param_4, CBulanci param_5, uint param_6, uint param_7, uint param_8);
	// !DECL 0x00406ba0 END

	CStaticText(RECT rect, CBulanci text, uint param_6, uint param_7, uint param_8, uint param_9) {
		CStaticText_BuildAt(rect.left, rect.top, rect.right, rect.bottom, text, param_6, param_7, param_8);
	}
};
STATIC_ASSERT(sizeof(CStaticText) == 0x98);

#endif
