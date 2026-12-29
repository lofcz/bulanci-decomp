#ifndef _C_LIST_VIEWER
#define _C_LIST_VIEWER

#include "CScroller.h"
#include "ViewRect.h"
#include "CDynPtrArray.h"
#include "CItemInfo.h"

class CListViewer : public CScroller {
    friend class CSessionList;

protected:
    uint layoutFlags;
    CDSImage::Point itemSize;
    uint : 32;
    CDynPtrArray items;
    CDynPtrArray selected;

public:
    enum { ClassId = 0x7dc };
    int GetItemWidth() const { return itemSize.x; }
    int Count() const { return items.size; }
    typedef CItemInfo Item;
    Item* ItemAt(int index) const { return static_cast<Item*>(items.entries[index]); }
    Item* SelectedItemAt(int index) const { return static_cast<Item*>(selected.entries[index]); }
    int SelectedCount() const { return selected.size; }

    enum LayoutFlags { ByRow = 0, ByColumn = 1, MultipleSelection = 4, NoSelection = 8 };
    enum { Append = -1 };
    struct ContentSize : public CDSRect::Size {
        ContentSize() { width = 0; height = 0; }
    };

    // !DECL 0x004041e0 BEGIN
    void CListViewer_GetContentAreaSize(ContentSize* size);
    // !DECL 0x004041e0 END
    // !DECL 0x00404240 BEGIN
    void GetVisibleRect(CDSRect* rect);
    // !DECL 0x00404240 END
    // !DECL 0x00404290 BEGIN
    void CListViewer_IndexToItemRect(int index, RECT* rect);
    // !DECL 0x00404290 END
    // !DECL 0x00404320 BEGIN
    void InvalidateItem(Item* item);
    // !DECL 0x00404320 END
    // !DECL 0x00404390 BEGIN
    void UpdateContentSize(const RECT& area);
    // !DECL 0x00404390 END
    // !DECL 0x004044f0 BEGIN
    void MapPointToContent(CDSImage::Point* result, const int* point);
    // !DECL 0x004044f0 END
    // !DECL 0x004058f0 BEGIN
    void SetScrollbarValues(int x, int y);
    // !DECL 0x004058f0 END
    // !DECL 0x00405b10 BEGIN
    void SetItemSize(int width, int height);
    // !DECL 0x00405b10 END
    // !DECL 0x00405b30 BEGIN
    Item* HitTestItem(int x, int y);
    // !DECL 0x00405b30 END
    // !DECL 0x00405bc0 BEGIN
    void ReindexItemsFrom(int index);
    // !DECL 0x00405bc0 END
    // !DECL 0x00405bf0 BEGIN
    void ClearSelectedItems();
    // !DECL 0x00405bf0 END
    // !DECL 0x00405c40 BEGIN
    void ClearContent();
    // !DECL 0x00405c40 END
    // !DECL 0x00405ca0 BEGIN
    bool ScrollToItem(int index);
    // !DECL 0x00405ca0 END
    // !DECL 0x00405dd0 BEGIN
    virtual void CDSView_SetRect(CDSRect* rect);
    // !DECL 0x00405dd0 END
    // !DECL 0x00405df0 BEGIN
    Item* FirstVisibleItem();
    // !DECL 0x00405df0 END
    // !DECL 0x00405e10 BEGIN
    Item* NextVisibleItem(const Item* current);
    // !DECL 0x00405e10 END
    // !DECL 0x00406d00 BEGIN
    virtual void RenderContent(const RECT& area);
    // !DECL 0x00406d00 END
    virtual void RenderItem(const RECT&, const CItemInfo*) {}
    // !DECL 0x00407710 BEGIN
    void InsertItemAt(CItemInfo* item, int index = Append);
    // !DECL 0x00407710 END
    // !DECL 0x00407f50 BEGIN
    CListViewer();
    // !DECL 0x00407f50 END
    // !DECL 0x00407fd0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00407fd0 END
    // !DECL 0x00407fe0 BEGIN
    // !DECL 0x00407fe0 END
    // !DECL 0x00407ff0 BEGIN
    // !DECL 0x00407ff0 END
    // !DECL 0x00408000 BEGIN
    // !DECL 0x00408000 END
    // !DECL 0x00408010 BEGIN
    // !DECL 0x00408010 END
    // !DECL 0x00408020 BEGIN
    virtual ~CListViewer();
    // !DECL 0x00408020 END
    // !DECL 0x004080d0 BEGIN
    void SetItemSelected(int index, uchar select);
    // !DECL 0x004080d0 END
    // !DECL 0x004081a0 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x004081a0 END
    // !DECL 0x00408330 BEGIN
    // !DECL 0x00408330 END
    // !DECL 0x00408c00 BEGIN
    CListViewer(ViewRect bounds, CDSImage::Point size, uint flags);
    // !DECL 0x00408c00 END
    // !DECL 0x004082c0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x004082c0 END
};
STATIC_ASSERT(sizeof(CListViewer) == 0xcc);

#endif
