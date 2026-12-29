#pragma once

#include "CScroller.h"
#include "ViewRect.h"
#include "CDynPtrArray.h"
#include "CItemInfo.h"

class CListViewer : public CScroller {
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
    Item* ItemAt(int index) const { return static_cast<Item*>(items[index]); }
    Item* SelectedItemAt(int index) const { return static_cast<Item*>(selected[index]); }
    int SelectedCount() const { return selected.size; }

    template<class T>
    T* ItemAt(int index) const { return static_cast<T*>(ItemAt(index)); }
    template<class T>
    T* SelectedItemAt(int index) const { return static_cast<T*>(SelectedItemAt(index)); }

    enum LayoutFlags { ByRow = 0, ByColumn = 1, MultipleSelection = 4, NoSelection = 8 };
    enum { Append = -1 };
    struct ContentSize : public CDSRect::Size {
        ContentSize() { width = 0; height = 0; }
    };

    void CListViewer_GetContentAreaSize(ContentSize* size);
    void GetVisibleRect(CDSRect* rect);
    void CListViewer_IndexToItemRect(int index, RECT* rect);
    void InvalidateItem(Item* item);
    void UpdateContentSize(const RECT& area);
    void MapPointToContent(CDSImage::Point* result, const int* point);
    void SetScrollbarValues(int x, int y);
    void SetItemSize(int width, int height);
    Item* HitTestItem(int x, int y);
    void ReindexItemsFrom(int index);
    void ClearSelectedItems();
    void ClearContent();
    bool ScrollToItem(int index);
    virtual void CDSView_SetRect(CDSRect* rect);
    Item* FirstVisibleItem();
    Item* NextVisibleItem(const Item* current);
    virtual void RenderContent(const RECT& area);
    virtual void RenderItem(const RECT&, const CItemInfo*) {}
    void InsertItemAt(CItemInfo* item, int index = Append);
    CListViewer();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CListViewer();
    void SetItemSelected(int index, uchar select);
    virtual void OnMouseDown(const int* point, ushort buttons);
    CListViewer(ViewRect bounds, CDSImage::Point size, uint flags);
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CListViewer) == 0xcc);
