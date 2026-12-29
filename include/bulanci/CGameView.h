#ifndef _C_GAME_VIEW
#define _C_GAME_VIEW

#include "CDSView.h"
#include "CDSImage.h"

class CGameView : public CDSView {
    friend class CGaming;
    friend class CShot;
    friend class CLevelScript;
protected:
    uchar state68;
    uchar active;
    uchar state6A;
    uchar state6B;
    int depthOffset;
    uchar slot;
    uchar unknown71[3];
    struct ViewRect {
        CDSImage::Point topLeft;
        CDSImage::Point bottomRight;

        void CopyTo(RECT& value) const {
            value.left = topLeft.x;
            value.top = topLeft.y;
            value.right = bottomRight.x;
            value.bottom = bottomRight.y;
        }
        operator RECT() const {
            RECT value;
            CopyTo(value);
            return value;
        }
    } collision;
    CGaming* gaming;
public:
    CGameView() { CGameView_InitGamingFields(); }
	// !DECL 0x00419530 BEGIN
	/* 419530 */ bool OverlapsEntity(const CGameView* other) const;
	// !DECL 0x00419530 END
	// !DECL 0x004165b0 BEGIN
	/* 4165B0 */ void PostDetach();
	// !DECL 0x004165b0 END
	// !DECL 0x00418fe0 BEGIN
	/* 418FE0 */ void SetDepthOffset(int offset);
	// !DECL 0x00418fe0 END
	// !DECL 0x00416f30 BEGIN
	/* 416F30 */ uchar* CGameView_GetClassTable();
	// !DECL 0x00416f30 END
	// !DECL 0x00417210 BEGIN
	/* 417210 */ virtual RECT* GetWorldCollisionRect(RECT* result) const;
	// !DECL 0x00417210 END
	// !DECL 0x00416f50 BEGIN
	/* 416F50 */ virtual int GetSpatialBucketKey() const;
	// !DECL 0x00416f50 END
    virtual void QueuePlayback(void* queue);
	// !DECL 0x00418c60 BEGIN
	/* 418C60 */ void* CGameView_CreateObject();
	// !DECL 0x00418c60 END
	// !DECL 0x00419010 BEGIN
	/* 419010 */ void CGameView_Update(int* param_1);
	// !DECL 0x00419010 END
	// !DECL 0x0041acf0 BEGIN
	/* 41ACF0 */ void CGameView_OnEvent(short param_1, uint param_2, uint* param_3);
	// !DECL 0x0041acf0 END

	// !DECL 0x00416590 BEGIN
	/* 416590 */ void CGameView_InitGamingFields();
	// !DECL 0x00416590 END
};
STATIC_ASSERT(sizeof(CGameView) == 0x88);

#endif
