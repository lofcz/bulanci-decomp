#pragma once

#include "CControls.h"
#include "CDSVideoPlayer.h"

class CSwitch : public CDSBitmap {
    enum Track { HoverTrack, IdleTrack, TrackCount };

    uchar group;
    CDSVideoPlayer player;
    bool selected;
    ushort command;
public:
    enum { ClassId = 0x7d3 };
    static ClassRegEntry classInfo;

    virtual ~CSwitch();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
    void PlayIdleTrack();
    void PlayHoverTrack();
    CSwitch();
    virtual void OnMouseEnter(const IDSImage::Point* point);
    virtual void OnMouseLeave(const IDSImage::Point* point);
    void Click();
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
    static void* __cdecl CreateObject();
    virtual void OnMouseUp(const IDSImage::Point* point, ushort buttons);

    CSwitch(int x, int y, uchar groupId, ushort commandId);
};

STATIC_ASSERT(sizeof(CSwitch) == 0xc8);
