#pragma once

#include "IDSInterface.h"

struct IDirectSoundBuffer;

class __declspec(novtable) IDSAudioSource : public IDSInterface {
public:
    enum { InterfaceId = 15 };
    static CDSClassRegistry interfaceInfo;

    typedef UINT_PTR Handle;

    struct Format {
        uint byteLength;
        ushort channels;
        ushort bitsPerSample;
        uint sampleRate;

        uint BytesPerSecond() const { return (bitsPerSample / 8) * channels * sampleRate; }
    };

    Format format;
private:
    friend class CDSAudioPlayer;
    IDirectSoundBuffer* cachedBuffer;
public:
    IDSAudioSource() : cachedBuffer(0) {}
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual ~IDSAudioSource();
    uint DurationMs() const;
    virtual void Preload() = 0;
    virtual Handle Open() = 0;
    virtual void Read(Handle& handle, void* buffer, uint size) = 0;
    virtual void Close(Handle handle) = 0;
};

STATIC_ASSERT(sizeof(IDSAudioSource::Handle) == 4);
STATIC_ASSERT(sizeof(IDSAudioSource::Format) == 12);
STATIC_ASSERT(sizeof(IDSAudioSource) == 0x14);
