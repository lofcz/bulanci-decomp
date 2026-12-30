#include "CLevelList.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CListBoxItem.h"
#include "CControls.h"

#if BULANCI_RELEASE >= 182
enum { LevelItemWidth = 180 };
#else
enum { LevelItemWidth = 190 };
#endif

CLevelList::CLevelList() : CListBox(ViewRect(30, 270, 230, 440), LevelItemWidth, ByRow) {}

void CLevelList::RenderItem(const RECT& bounds, const CItemInfo* entry) {
    const CListBoxItem* item = static_cast<const CListBoxItem*>(entry);
    if (!item->IsSelected())
        style.color = ControlColor::NormalTint;
    RECT area = bounds;
    area.left += LevelTextInset;
    area.right -= TextInset;
    const wchar_t* text = item->Text() ? item->Text() : emptyText;
    Font()->LayOutAndRender(text, &area, dsApp->GetBackBuffer(), style);
    style.color = CDSFont::TextStyle::UseGlyphColors;
}

void CLevelList::AddLevel(Level* level) {
    InsertItemAt(new CListBoxItem(level->title, level));
}

void CLevelList::SelectLevel(CDsString guid) {
    for (int i = Count(); i;) {
        Level* level = ItemAt(--i)->GetLevel();
        if (level->guid.Compare(guid) == 0) {
            SetItemSelected(i, true);
            break;
        }
    }
}

DS_IMPLEMENT_CLASS(CLevelList, CListBox);
