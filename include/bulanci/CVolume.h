#pragma once

#include "CScrollBar.h"
#include "IDSStream.h"
#include "CDSAudioPlayer.h"

class CVolume : public CScrollBar {
    CDSStreamReference<CDSAudioPlayer> preview;
public:
    enum { ClassId = 0x80b };

    CVolume() {}
    virtual ClassRegEntry* GetObjectClassTable();
    CVolume(const ViewRect& bounds, const uint* resources);
    void StopAudioPreview();
    virtual void OnMouseUp(const int* point, ushort buttons);
    static void* __cdecl CreateObject();
    virtual ~CVolume();
    virtual void OnMouseDown(const int* point, ushort buttons);
};
STATIC_ASSERT(sizeof(CVolume) == 0xd0);
