#ifndef BULANCI_CDS_WAV_H
#define BULANCI_CDS_WAV_H

#include <globals.h>
#include "IDSInterface.h"
#include "IDSStream.h"
#include "CDSDSPtr.h"

struct IDirectSoundBuffer;

class __declspec(novtable) IDSAudioSource : public IDSInterface {
protected:
    static uint& ByteOffset(void** handle) { return reinterpret_cast<uint&>(*handle); }

public:
    enum { InterfaceId = 15 };

    struct Format {
        uint length;
        ushort channels;
        ushort bitsPerSample;
        uint rate;

        uint BytesPerSecond() const { return (bitsPerSample / 8) * channels * rate; }
    };

    Format format;
    IDirectSoundBuffer* deviceBuffer;

    IDSAudioSource() : deviceBuffer(0) {}
    // !DECL 0x0041a510 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x0041a510 END
    // !DECL 0x00439fe0 BEGIN
    virtual ~IDSAudioSource();
    // !DECL 0x00439fe0 END
    // !DECL 0x0043a000 BEGIN
    uint DurationMs() const;
    // !DECL 0x0043a000 END
    virtual void GetSourceInfo() = 0;
    virtual void* Open() = 0;
    virtual void Read(void** handle, void* buffer, uint size) = 0;
    virtual void Close(void* handle) = 0;
};

class CDSWav : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
protected:
    CDSStreamRef source;
    longlong dataOffset;

public:
    // !DECL 0x0043b9f0 BEGIN
    static void* CreateObject();
    // !DECL 0x0043b9f0 END
    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x0043ba30 BEGIN
    virtual void GetSourceInfo();
    // !DECL 0x0043ba30 END
    virtual void Close(void*) {}
    // !DECL 0x0041a550 BEGIN
    // !DECL 0x0041a550 END
    // !DECL 0x0041a520 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0041a520 END
    // !DECL 0x0041a530 BEGIN
    // !DECL 0x0041a530 END
    // !DECL 0x0041a540 BEGIN
    // !DECL 0x0041a540 END
    // !DECL 0x0041bbe0 BEGIN
    // !DECL 0x0041bbe0 END
    // !DECL 0x00433040 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00433040 END
    // !DECL 0x00433070 BEGIN
    // !DECL 0x00433070 END
    // !DECL 0x004330a0 BEGIN
    // !DECL 0x004330a0 END
    // !DECL 0x0043b950 BEGIN
    virtual void* Open();
    // !DECL 0x0043b950 END
    // !DECL 0x0043b960 BEGIN
    virtual void Read(void** handle, void* buffer, uint size);
    // !DECL 0x0043b960 END
};

#endif
