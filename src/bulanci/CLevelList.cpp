#include "CLevelList.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END
#include "CDSApp.h"
#include "CListBoxItem.h"
#include "CControls.h"

// !FUNC 0x0040b0c0 BEGIN
CLevelList::CLevelList() : CListBox(ViewRect(30, 270, 230, 440), 190, ByRow) {}
// !FUNC 0x0040b0c0 END

// !FUNC 0x0040b120 BEGIN
ClassRegEntry* CLevelList::GetObjectClassTable() {
    return &levelListClass;
}
// !FUNC 0x0040b120 END

// !FUNC 0x0040ba30 BEGIN
void* __cdecl CLevelList::CreateObject() {
    return new CLevelList;
}
// !FUNC 0x0040ba30 END

// !FUNC 0x0040d490 BEGIN
void CLevelList::RenderItem(const RECT& bounds, const CItemInfo* entry) {
    const CListBoxItem* item = static_cast<const CListBoxItem*>(entry);
    if (!item->IsSelected())
        style.color = ControlColor::NormalTint;
    RECT area = bounds;
    area.left += LevelTextInset;
    area.right -= TextInset;
    const wchar_t* text = item->Text() ? item->Text() : emptyListText;
    Font()->LayOutAndRender(text, &area, dsApp->GetBackBuffer(), style);
    style.color = CDSFont::TextStyle::UseGlyphColors;
}
// !FUNC 0x0040d490 END

// !FUNC 0x0040d360 BEGIN
void CLevelList::AddLevel(Level* level) {
    InsertItemAt(new CListBoxItem(level->title, reinterpret_cast<uint>(level)));
}
// !FUNC 0x0040d360 END

// !FUNC 0x0040d3f0 BEGIN
void CLevelList::SelectLevel(CDsString name) {
    for (int i = Count(); i; ) {
        Level* level = ItemLevel(ItemAt(--i));
        if (level->name.Compare(name) == 0) {
            SetItemSelected(i, true);
            break;
        }
    }
}
// !FUNC 0x0040d3f0 END

// !FUNC 0x0047b9b0 BEGIN
ClassRegEntry levelListClass(CLevelList::ClassId, &listBoxClass, CLevelList::CreateObject);
// !FUNC 0x0047b9b0 END

// !FUNC 0x0047e180 BEGIN
// !FUNC 0x0047e180 END
