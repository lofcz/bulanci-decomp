#ifndef BULANCI_IDS_AUDIO_SOURCE_H
#define BULANCI_IDS_AUDIO_SOURCE_H

#include "IDSInterface.h"

struct IDirectSoundBuffer;

class __declspec(novtable) IDSAudioSource : public IDSInterface {
protected:
    static uint& ByteOffset(void** handle) { return reinterpret_cast<uint&>(*handle); }

public:
    enum { InterfaceId = 15 };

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

STATIC_ASSERT(sizeof(IDSAudioSource::Format) == 12);
STATIC_ASSERT(sizeof(IDSAudioSource) == 0x14);

#endif
