#ifndef BULANCI_CDS_WAV_STREAM_H
#define BULANCI_CDS_WAV_STREAM_H

#include "CDSWav.h"
#include "CDSResInfo.h"

class CDSWavStream : public CDSWav, public IDSStreamable, public IDSResource {
public:
    enum { ClassId = 0x2b };

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }

    // !DECL 0x0041a5c0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0041a5c0 END

    // !DECL 0x0041a5d0 BEGIN
    // !DECL 0x0041a5d0 END

    // !DECL 0x0041a5e0 BEGIN
    // !DECL 0x0041a5e0 END

    // !DECL 0x0041a5f0 BEGIN
    // !DECL 0x0041a5f0 END

    // !DECL 0x0041a600 BEGIN
    // !DECL 0x0041a600 END

    // !DECL 0x0041a610 BEGIN
    // !DECL 0x0041a610 END

    // !DECL 0x0041a620 BEGIN
    // !DECL 0x0041a620 END

    // !DECL 0x0041a630 BEGIN
    // !DECL 0x0041a630 END

    // !DECL 0x0041a640 BEGIN
    // !DECL 0x0041a640 END

    // !DECL 0x0041bc00 BEGIN
    // !DECL 0x0041bc00 END

    // !DECL 0x00428dd0 BEGIN
    // !DECL 0x00428dd0 END

    // !DECL 0x0043bab0 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x0043bab0 END

    // !DECL 0x0043bb00 BEGIN
    static void* CreateObject();
    // !DECL 0x0043bb00 END

    // !DECL 0x0043bb50 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x0043bb50 END

};

STATIC_ASSERT(sizeof(CDSWavStream) == 0x40);

#endif
