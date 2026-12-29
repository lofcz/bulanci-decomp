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
    DS_DECLARE_CLASS(0x7d3);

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
    virtual void OnMouseUp(const IDSImage::Point* point, ushort buttons);

    CSwitch(int x, int y, uchar groupId, ushort commandId);
};

C_ASSERT(sizeof(CSwitch) == 0xc8);
