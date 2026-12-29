#pragma once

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

    virtual ~CSwitch();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnMouseDown(const int* point, ushort buttons);
    void CSwitch_PlayIdleTrack();
    void PlayHoverTrack();
    CSwitch();
    virtual void OnMouseEnter(const int* point);
    virtual void OnMouseLeave(const int* point);
    void Click();
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    static void* __cdecl CreateObject();
    virtual void OnMouseUp(const int* point, ushort buttons);

    CSwitch(int x, int y, uchar groupId, ushort commandId);
};

STATIC_ASSERT(sizeof(CSwitch) == 0xc8);
