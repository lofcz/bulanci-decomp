#include "CLevelList.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CListBoxItem.h"
#include "CControls.h"

CLevelList::CLevelList() : CListBox(ViewRect(30, 270, 230, 440), 190, ByRow) {}

ClassRegEntry* CLevelList::GetObjectClassTable() {
    return &levelListClass;
}

void* __cdecl CLevelList::CreateObject() {
    return new CLevelList;
}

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

void CLevelList::AddLevel(Level* level) {
    InsertItemAt(new CListBoxItem(level->title, reinterpret_cast<uint>(level)));
}

void CLevelList::SelectLevel(CDsString name) {
    for (int i = Count(); i; ) {
        Level* level = ItemLevel(ItemAt(--i));
        if (level->name.Compare(name) == 0) {
            SetItemSelected(i, true);
            break;
        }
    }
}

ClassRegEntry levelListClass(CLevelList::ClassId, &listBoxClass, CLevelList::CreateObject);
