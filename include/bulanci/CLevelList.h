#pragma once

#include "CListBox.h"
#include "CBulanciConfigStore.h"

class CLevelList : public CListBox {
    typedef CBulanciConfigStore::Level Level;
    enum { LevelTextInset = 5 };

public:
    enum { ClassId = 0x80c };
    static ClassRegEntry classInfo;

    int SelectionCount() const { return SelectedCount(); }
    Level* SelectedLevel() const { return SelectedItemAt(0)->GetLevel(); }

    CLevelList();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
    virtual void RenderItem(const RECT& bounds, const CItemInfo* entry);

    void AddLevel(Level* level);
    void SelectLevel(CDsString guid);
};
