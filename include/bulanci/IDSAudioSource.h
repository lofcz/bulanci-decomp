#pragma once

#include "IDSInterface.h"
#include <limits.h>

struct IDirectSoundBuffer;

class __declspec(novtable) IDSAudioSource : public IDSInterface {
public:
    enum { InterfaceId = 15 };
    static CDSClassRegistry interfaceInfo;

    typedef UINT_PTR Handle;

    struct Format {
        enum { MillisecondsPerSecond = 1000 };

        uint byteLength;
        ushort channels;
        ushort bitsPerSample;
        uint sampleRate;

        uint BytesPerSample() const { return bitsPerSample / CHAR_BIT; }
        uint BytesPerSecond() const { return BytesPerSample() * channels * sampleRate; }
        uint BufferBytes(uint durationMs) const {
            return BytesPerSecond() * durationMs / MillisecondsPerSecond;
        }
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

C_ASSERT(sizeof(IDSAudioSource::Handle) == 4);
C_ASSERT(sizeof(IDSAudioSource::Format) == 12);
C_ASSERT(sizeof(IDSAudioSource) == 0x14);
