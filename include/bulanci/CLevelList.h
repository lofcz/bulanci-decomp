#pragma once

#include "CListBox.h"
#include "CBulanciConfigStore.h"

class CLevelList : public CListBox {
    typedef CBulanciConfigStore::Level Level;
    enum { LevelTextInset = 5 };

    static Level* ItemLevel(const CItemInfo* item) {
        return reinterpret_cast<Level*>(item->Associated());
    }
public:
    enum { ClassId = 0x80c };

    int SelectionCount() const { return SelectedCount(); }
    Level* SelectedLevel() const { return ItemLevel(SelectedItemAt(0)); }

    CLevelList();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
    virtual void RenderItem(const RECT& bounds, const CItemInfo* entry);

    void AddLevel(Level* level);
    void SelectLevel(CDsString name);
};
