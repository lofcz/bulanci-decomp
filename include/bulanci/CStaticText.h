#pragma once

#include "CDSView.h"
#include "CDsString.h"
#include "CDSFont.h"
#include "ViewRect.h"
#include "IDSStream.h"

class CStaticText : public CDSView {
public:
    enum { ClassId = 0x7d7, StyleColorCount = 4 };
    static ClassRegEntry classInfo;

    static uint defaultColors[StyleColorCount];

    static const wchar_t* DisplayText(const CDsString& text) {
        return text.Data() ? text.Data() : CDsString::emptyText;
    }

    typedef CDSReference<CDSFont> FontReference;
    typedef CDSFont::TextStyle TextStyle;
private:
    FontReference font;
    TextStyle style;
    CDsString label;
    uint styleColors[StyleColorCount];
    bool useGlyphColors;
public:
    void UseGlyphColors() { useGlyphColors = true; }
    void SetLabel(CDsString text);
    void SetLayout(int charSpacing, int lineSpacing);
    static void* __cdecl CreateObject();
    void SetColors(uint* colors, int count);
    CStaticText();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CStaticText();
    virtual void Render();
    CStaticText(CDSImage::Point origin, CDsString text, uint charSpacing, uint fontId);
    CStaticText(ViewRect area, CDsString text, int charSpacing, int options, uint fontId);
};
STATIC_ASSERT(sizeof(CStaticText) == 0x98);
