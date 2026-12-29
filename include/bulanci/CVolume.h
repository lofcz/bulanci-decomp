#ifndef _C_VOLUME
#define _C_VOLUME

#include "CScrollBar.h"
#include "IDSStream.h"
#include "CDSAudioPlayer.h"

class CVolume : public CScrollBar {
    CDSStreamReference<CDSAudioPlayer> preview;

public:
    enum { ClassId = 0x80b };

    CVolume() {}
    // !DECL 0x0040be30 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040be30 END
    // !DECL 0x0040be40 BEGIN
    // !DECL 0x0040be40 END
    // !DECL 0x0040be50 BEGIN
    // !DECL 0x0040be50 END
    // !DECL 0x0040be60 BEGIN
    // !DECL 0x0040be60 END
    // !DECL 0x0040be70 BEGIN
    // !DECL 0x0040be70 END
    // !DECL 0x0040e1b0 BEGIN
    CVolume(const ViewRect& bounds, const uint* resources);
    // !DECL 0x0040e1b0 END
    // !DECL 0x0040e230 BEGIN
    void StopAudioPreview();
    // !DECL 0x0040e230 END
    // !DECL 0x0040e270 BEGIN
    virtual void OnMouseUp(const int* point, ushort buttons);
    // !DECL 0x0040e270 END
    // !DECL 0x0040f140 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040f140 END
    // !DECL 0x0040fa70 BEGIN
    virtual ~CVolume();
    // !DECL 0x0040fa70 END
    // !DECL 0x0040fb00 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x0040fb00 END
    // !DECL 0x0040fc00 BEGIN
    // !DECL 0x0040fc00 END
};
STATIC_ASSERT(sizeof(CVolume) == 0xd0);

#endif
