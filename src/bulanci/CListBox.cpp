#include "CControls.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "GameResource.h"

const wchar_t* CListBox::emptyText = L"";

CListBox::~CListBox() {}

ClassRegEntry* CListBox::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CListBox::CreateObject() {
    return new CListBox;
}

CListBox::CListBox(ViewRect bounds, int itemWidth, uint layoutFlags)
    : CListViewer(bounds, CDSImage::Point(itemWidth, RowHeight), layoutFlags) {
    font.Reset(dsApp->resources->GetResourceAs<CDSFont>(GameResource::DefaultFont));
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = CDSFont::TextStyle::Middle;
    style.SetSpacing(1, 0);
    style.colors = CStaticText::defaultColors;
}

ClassRegEntry CListBox::classInfo(ClassId, &CListViewer::classInfo, CreateObject);
