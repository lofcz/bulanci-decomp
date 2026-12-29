#include "CLevelList.h"
#include "CDSApp.h"
#include "CListBoxItem.h"
#include "_Globals.h"

// !FUNC 0x0040b0c0 BEGIN
/* 40B0C0-40B11B 0005B */
CLevelList::CLevelList() : CListBox(ViewRect(30, 270, 230, 440), 190, 0) {}
// !FUNC 0x0040b0c0 END

// !FUNC 0x0040b120 BEGIN
/* 40B120-40B126 00006 */
char** CLevelList::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b36b8);
}
// !FUNC 0x0040b120 END

// !FUNC 0x0040d490 BEGIN
/* 40D490-40D51E 0008E */
void CLevelList::RenderItem(const RECT& bounds, const CListBoxItem* item) {
    if (!(item->Flags() & 1))
        style.color = 0x858585;
    RECT area = bounds;
    area.left += 5;
    area.right -= 2;
    const wchar_t* text = item->Text() ? item->Text() : *reinterpret_cast<const wchar_t* const*>(&PTR_DAT_004ae7a8);
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* raster = app->GetBackBuffer();
    reinterpret_cast<_Globals*>(font.value)->TextShaper_LayOutAndRender(
        text, &area, raster, &style.flags);
    style.color = 0xffffffff;
}
// !FUNC 0x0040d490 END

// !FUNC 0x0040d3f0 BEGIN
/* 40D3F0-40D48D 0009D */
void CLevelList::CStartGame2_SelectPlayerByName(wchar_t* param_1) { STUB_BODY(); }
// !FUNC 0x0040d3f0 END

