#pragma once

#include "CListBox.h"
#include "CBulanciConfigStore.h"

class CLevelList : public CListBox {
    typedef CBulanciConfigStore::Level Level;
    enum { LevelTextInset = 5 };

public:
    DS_DECLARE_CLASS(CLevelList);

    int SelectionCount() const { return SelectedCount(); }
    Level* SelectedLevel() const { return SelectedItemAt(0)->GetLevel(); }

    CLevelList();
    virtual void RenderItem(const RECT& bounds, const CItemInfo* entry);

    void AddLevel(Level* level);
    void SelectLevel(CDsString guid);
};
