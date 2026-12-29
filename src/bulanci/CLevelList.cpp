#include "CLevelList.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END
#include "CDSApp.h"
#include "CListBoxItem.h"
#include "CDSFont.h"

// !FUNC 0x0040b0c0 BEGIN
/* 40B0C0-40B11B 0005B */
CLevelList::CLevelList() : CListBox(ViewRect(30, 270, 230, 440), 190, 0) {}
// !FUNC 0x0040b0c0 END

// !FUNC 0x0040b120 BEGIN
/* 40B120-40B126 00006 */
ClassRegEntry* CLevelList::GetObjectClassTable() {
    return &DAT_004b36b8;
}
// !FUNC 0x0040b120 END

// !FUNC 0x0040ba30 BEGIN
void* __cdecl CLevelList::CreateObject() {
    return new CLevelList;
}
// !FUNC 0x0040ba30 END

// !FUNC 0x0040d490 BEGIN
/* 40D490-40D51E 0008E */
void CLevelList::RenderItem(const RECT& bounds, const CItemInfo* entry) {
    const CListBoxItem* item = static_cast<const CListBoxItem*>(entry);
    if (!(item->Flags() & 1))
        style.color = 0x858585;
    RECT area = bounds;
    area.left += 5;
    area.right -= 2;
    const wchar_t* text = item->Text() ? item->Text() : *reinterpret_cast<const wchar_t* const*>(&PTR_DAT_004ae7a8);
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* raster = app->GetBackBuffer();
    font.value->LayOutAndRender(
        text, &area, raster, &style.flags);
    style.color = 0xffffffff;
}
// !FUNC 0x0040d490 END

// !FUNC 0x0040d360 BEGIN
void CLevelList::AddLevel(CBulanciConfigStore::Level* level) {
    InsertItemAt(new CListBoxItem(level->title, reinterpret_cast<uint>(level)));
}
// !FUNC 0x0040d360 END

// !FUNC 0x0040d3f0 BEGIN
void CLevelList::SelectLevel(CDsString name) {
    for (int i = items.size; i; ) {
        CItemInfo* item = static_cast<CItemInfo*>(items.entries[--i]);
        CBulanciConfigStore::Level* level =
            reinterpret_cast<CBulanciConfigStore::Level*>(item->Associated());
        if (level->name.Compare(name) == 0) {
            SetItemSelected(i, 1);
            break;
        }
    }
}
// !FUNC 0x0040d3f0 END

// !FUNC 0x0047b9b0 BEGIN
ClassRegEntry DAT_004b36b8(0x80c, &DAT_004b33e0, CLevelList::CreateObject);
// !FUNC 0x0047b9b0 END

// !FUNC 0x0047e180 BEGIN
// Compiler-generated cleanup for DAT_004b36b8.
// !FUNC 0x0047e180 END
