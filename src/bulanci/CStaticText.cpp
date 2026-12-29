#include "CControls.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include <string.h>

uint CStaticText::defaultColors[StyleColorCount] = {
    0, ControlColor::Text, ControlColor::TextMidtone, ControlColor::TextShade
};

ClassRegEntry CStaticText::classInfo(ClassId, &CDSView::classInfo, CreateObject);

void CStaticText::SetColors(uint* colors, int count) {
    memcpy(styleColors, colors, count * sizeof(*colors));
}

CStaticText::CStaticText() {
    for (int i = 0; i < StyleColorCount; ++i)
        styleColors[i] = TextStyle::UseGlyphColors;
}

ClassRegEntry* CStaticText::GetObjectClassTable() {
    return &classInfo;
}

CStaticText::~CStaticText() {}

void CStaticText::SetLabel(CDsString text) {
    label = text;
    if (style.flags & TextStyle::Fit) {
        CDSRect area = bounds;
        font->LayOutAndRender(DisplayText(label), &area, 0, style);
        AdaptDisplayRect(&area);
    }
    Invalidate(0, false);
}

void CStaticText::SetLayout(int charSpacing, int lineSpacing) {
    style.charSpacing = charSpacing;
    style.lineSpacing = lineSpacing;
    TextStyle& layout = style;
    if (layout.flags & TextStyle::Fit) {
        CDSRect area = bounds;
        font->LayOutAndRender(DisplayText(label), &area, 0, layout);
        AdaptDisplayRect(&area);
    } else {
        Invalidate(0, false);
    }
}

void* __cdecl CStaticText::CreateObject() {
    return new CStaticText;
}

CStaticText::CStaticText(CDSImage::Point origin, CDsString text, uint charSpacing, uint fontId) {
    for (int i = 0; i < StyleColorCount; ++i)
        styleColors[i] = TextStyle::UseGlyphColors;
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.colors = styleColors;
    TextStyle& layout = style;
    layout.flags = TextStyle::Fit;
    style.charSpacing = charSpacing;
    style.lineSpacing = 0;
    label = text;
    font.Reset(dsApp->resources->GetResourceAs<CDSFont>(fontId));
    bounds.SetOrigin(origin);
    font->LayOutAndRender(DisplayText(label), &bounds, 0, layout);
    useGlyphColors = false;
    SetColors(defaultColors, StyleColorCount);
}

CStaticText::CStaticText(ViewRect area, CDsString text, int charSpacing, int options, uint fontId) {
    uint* colors = styleColors;
    for (int i = 0; i < StyleColorCount; ++i)
        colors[i] = TextStyle::UseGlyphColors;
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = options & ~TextStyle::Fit;
    style.colors = colors;
    style.SetSpacing(charSpacing, 0);
    label = text;
    font.Reset(dsApp->resources->GetResourceAs<CDSFont>(fontId));
    area.CopyTo(bounds);
    useGlyphColors = false;
    SetColors(defaultColors, StyleColorCount);
}
