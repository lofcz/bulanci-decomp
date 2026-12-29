#pragma once

#include "CScrollBar.h"
#include "IDSStream.h"
#include "CDSAudioPlayer.h"

class CVolume : public CScrollBar {
    CDSReference<CDSAudioPlayer> preview;

public:
    DS_DECLARE_CLASS(0x80b);

    CVolume() {}
    virtual ClassRegEntry* GetObjectClassTable();
    CVolume(const ViewRect& bounds, const uint* resources);
    void StopAudioPreview();
    virtual void OnMouseUp(const IDSImage::Point* point, ushort buttons);
    virtual ~CVolume();
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
};
C_ASSERT(sizeof(CVolume) == 0xd0);
