#ifndef _C_LIST_VIEWER
#define _C_LIST_VIEWER

#include "CDSView.h"
#include "CDynPtrArray.h"

class CScrollBar;

class CListViewer : public CDSView {
    friend class CSessionList;
    uchar controlState[0x18];
    int scrollX;
    int scrollY;
    int width;
    int height;
    CScrollBar* horizontal;
    CScrollBar* vertical;
    int unknown98;
    uint layoutFlags;
    int itemWidth;
    int itemHeight;
    int unknownA8;
    CDynPtrArray items;
    CDynPtrArray selected;

public:
    struct Item : public CDSObject {
        int index;
        void* associated;
        uint flags;
    };
    enum LayoutFlags { ByColumn = 1, MultipleSelection = 4, NoSelection = 8 };
    struct ContentSize {
        int width, height;
        ContentSize() : width(0), height(0) {}
    };
    struct ItemRect : public RECT {
        ItemRect() {
            left = 0;
            top = 0;
            right = 0;
            bottom = 0;
        }
        void Offset(int x, int y) {
            left += x;
            top += y;
            right += x;
            bottom += y;
        }
    };
	// !DECL 0x00404100 BEGIN
	/* 404100 */ int CListViewer_GetScrollbarThickness();
	// !DECL 0x00404100 END
	// !DECL 0x004041e0 BEGIN
	/* 4041E0 */ void CListViewer_GetContentAreaSize(ContentSize* size);
	// !DECL 0x004041e0 END
	// !DECL 0x00404290 BEGIN
	/* 404290 */ void CListViewer_IndexToItemRect(int index, RECT* rect);
	// !DECL 0x00404290 END
	// !DECL 0x00404320 BEGIN
	/* 404320 */ void InvalidateItem(Item* item);
	// !DECL 0x00404320 END
	// !DECL 0x004058f0 BEGIN
	/* 4058F0 */ void SetScrollbarValues(int x, int y);
	// !DECL 0x004058f0 END
	// !DECL 0x00405b30 BEGIN
	/* 405B30 */ void* CListViewer_HitTestItem(int x, int y);
	// !DECL 0x00405b30 END
	// !DECL 0x00405bf0 BEGIN
	/* 405BF0 */ void ClearSelectedItems();
	// !DECL 0x00405bf0 END
	// !DECL 0x00405ca0 BEGIN
	/* 405CA0 */ bool ScrollToItem(int index);
	// !DECL 0x00405ca0 END
	// !DECL 0x00405dd0 BEGIN
	/* 405DD0 */ uchar CListViewer_OnMouseClick(int* param_1);
	// !DECL 0x00405dd0 END
	// !DECL 0x00405df0 BEGIN
	/* 405DF0 */ void* CListViewer_RefreshHitTestAtScroll();
	// !DECL 0x00405df0 END
	// !DECL 0x00405e10 BEGIN
	/* 405E10 */ void* CListViewer_AddItem(void* param_1);
	// !DECL 0x00405e10 END
	// !DECL 0x00406d00 BEGIN
	/* 406D00 */ uchar CListViewer_RenderItems(int* param_1);
	// !DECL 0x00406d00 END
	// !DECL 0x00407f50 BEGIN
	/* 407F50 */ uint* CListViewer_ctor(uint* param_1);
	// !DECL 0x00407f50 END
	// !DECL 0x00407fd0 BEGIN
	/* 407FD0 */ uchar* CListViewer_GetTypeDescriptor();
	// !DECL 0x00407fd0 END
	// !DECL 0x00407fe0 BEGIN
	/* 407FE0 */ uchar CListViewer_ScalarDeletingDtor_thunk_Sub68(uchar param_1);
	// !DECL 0x00407fe0 END
	// !DECL 0x00407ff0 BEGIN
	/* 407FF0 */ uchar CListViewer_ScalarDeletingDtor_thunk(uchar param_1);
	// !DECL 0x00407ff0 END
	// !DECL 0x00408000 BEGIN
	/* 408000 */ uchar CListViewer_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x00408000 END
	// !DECL 0x00408010 BEGIN
	/* 408010 */ uchar CListViewer_ScalarDeletingDtor_thunk_00408010(uchar param_1);
	// !DECL 0x00408010 END
	// !DECL 0x00408020 BEGIN
	/* 408020 */ void CListViewer_dtor(uchar param_1);
	// !DECL 0x00408020 END
	// !DECL 0x004080d0 BEGIN
	/* 4080D0 */ void SetItemSelected(int index, uchar select);
	// !DECL 0x004080d0 END
	// !DECL 0x004081a0 BEGIN
	/* 4081A0 */ uchar CListViewer_OnFocusSelectItem(int* param_1);
	// !DECL 0x004081a0 END
	// !DECL 0x00408330 BEGIN
	/* 408330 */ void* CListViewer_vDtor(uchar param_1);
	// !DECL 0x00408330 END
	// !DECL 0x00408c00 BEGIN
	/* 408C00 */ void* CListViewer_BuildAt(int param_1, int param_2, uint param_3, int param_4, int param_5, int param_6, uint param_7);
	// !DECL 0x00408c00 END
};
STATIC_ASSERT(sizeof(CListViewer) == 0xcc);

#endif
