#pragma once

#include "CDSView.h"
#include "CDsString.h"
#include "CDSFont.h"
#include "ViewRect.h"
#include "IDSStream.h"

class CStaticText : public CDSView {
    friend class CPanel;
    friend class CScore;
    friend class CScoreItem;
public:
    enum { ClassId = 0x7d7, StyleColorCount = 4 };
    enum FontResource { ButtonFont = 0x100ae, DefaultFont = 0x100af, MenuFont = 0x100b0 };

    static const wchar_t* DisplayText(const CDsString& text) {
        return text.Data() ? text.Data() : emptyControlText;
    }

    typedef CDSStreamReference<CDSFont> FontReference;
    typedef CDSFont::TextStyle TextStyle;
private:
    FontReference font;
    TextStyle style;
    CDsString label;
    uint styleColors[StyleColorCount];
    bool customColor;
public:
    void UseGlyphColors() { customColor = true; }
    void SetLabel(CDsString text);
    void SetLayout(int charSpacing, int lineSpacing);
    static void* __cdecl CreateObject();
    void CStaticText_SetStyle(uint* colors, int count);
    CStaticText();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CStaticText();
    virtual void Render();
    CStaticText(CDSImage::Point origin, CDsString text, uint charSpacing, uint fontId);
    CStaticText(ViewRect area, CDsString text, int charSpacing, int options, uint fontId);
};
STATIC_ASSERT(sizeof(CStaticText) == 0x98);
