#ifndef _C_LEVEL_LIST
#define _C_LEVEL_LIST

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

    // !DECL 0x0040b0c0 BEGIN
    CLevelList();
    // !DECL 0x0040b0c0 END
    // !DECL 0x0040b120 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040b120 END
    // !DECL 0x0040ba30 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040ba30 END
    // !DECL 0x0040d490 BEGIN
    virtual void RenderItem(const RECT& bounds, const CItemInfo* entry);
    // !DECL 0x0040d490 END

    // !DECL 0x0040d360 BEGIN
    void AddLevel(Level* level);
    // !DECL 0x0040d360 END
    // !DECL 0x0040d3f0 BEGIN
    void SelectLevel(CDsString name);
    // !DECL 0x0040d3f0 END
};

#endif
