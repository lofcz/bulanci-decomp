#ifndef _C_LEVEL_LIST
#define _C_LEVEL_LIST

#include "CListBox.h"
#include "CBulanci.h"

class CLevelList : public CListBox {
public:
    int SelectionCount() const { return selected.size; }
    CBulanciConfigStore::Level* SelectedLevel() const {
        CItemInfo* item = static_cast<CItemInfo*>(selected.entries[0]);
        return reinterpret_cast<CBulanciConfigStore::Level*>(item->Associated());
    }

	// !DECL 0x0040b0c0 BEGIN
	/* 40B0C0 */ CLevelList();
	// !DECL 0x0040b0c0 END
	// !DECL 0x0040b120 BEGIN
	/* 40B120 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040b120 END
    // !DECL 0x0040ba30 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040ba30 END
	// !DECL 0x0040d490 BEGIN
	/* 40D490 */ virtual void RenderItem(const RECT& bounds, const CItemInfo* entry);
	// !DECL 0x0040d490 END

    // !DECL 0x0040d360 BEGIN
    void AddLevel(CBulanciConfigStore::Level* level);
    // !DECL 0x0040d360 END
	// !DECL 0x0040d3f0 BEGIN
	/* 40D3F0 */ void SelectLevel(CDsString name);
	// !DECL 0x0040d3f0 END
};

#endif
