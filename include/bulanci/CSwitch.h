#ifndef _C_SWITCH
#define _C_SWITCH

#include "CControls.h"
#include "CDSVideoPlayer.h"

class CSwitch : public CDSBitmap {
    enum Track { HoverTrack, IdleTrack, TrackCount };
    enum { HoverAnimation = 0x100d4, IdleAnimation = 0x100d5 };

    uchar group;
    CDSVideoPlayer player;
    bool selected;
    ushort command;

public:
    enum { ClassId = 0x7d3 };

    // !DECL 0x00423950 BEGIN
    virtual ~CSwitch();
    // !DECL 0x00423950 END
    // !DECL 0x004239e0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004239e0 END
    // !DECL 0x004239f0 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x004239f0 END
    // !DECL 0x00423ad0 BEGIN
    // !DECL 0x00423ad0 END
    // !DECL 0x00423ae0 BEGIN
    // !DECL 0x00423ae0 END
    // !DECL 0x00423af0 BEGIN
    // !DECL 0x00423af0 END
    // !DECL 0x00423b00 BEGIN
    // !DECL 0x00423b00 END
    // !DECL 0x00423b30 BEGIN
    // !DECL 0x00423b30 END
    // !DECL 0x00423ef0 BEGIN
    void CSwitch_PlayIdleTrack();
    // !DECL 0x00423ef0 END
    // !DECL 0x00423f20 BEGIN
    void PlayHoverTrack();
    // !DECL 0x00423f20 END
    // !DECL 0x004244a0 BEGIN
    CSwitch();
    // !DECL 0x004244a0 END
    // !DECL 0x00424cf0 BEGIN
    virtual void OnMouseEnter(const int* point);
    // !DECL 0x00424cf0 END
    // !DECL 0x00424d10 BEGIN
    virtual void OnMouseLeave(const int* point);
    // !DECL 0x00424d10 END
    // !DECL 0x00424d30 BEGIN
    void Click();
    // !DECL 0x00424d30 END
    // !DECL 0x00424dc0 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x00424dc0 END
    // !DECL 0x00424e10 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    // !DECL 0x00424e10 END
    // !DECL 0x00425160 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00425160 END
    // !DECL 0x00425260 BEGIN
    virtual void OnMouseUp(const int* point, ushort buttons);
    // !DECL 0x00425260 END

    // !DECL 0x00424bc0 BEGIN
    CSwitch(int x, int y, uchar groupId, ushort commandId);
    // !DECL 0x00424bc0 END
};

STATIC_ASSERT(sizeof(CSwitch) == 0xc8);

#endif
