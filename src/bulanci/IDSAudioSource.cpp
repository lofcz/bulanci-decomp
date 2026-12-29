#include "IDSAudioSource.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"

DS_REGISTER_INTERFACE(IDSAudioSource);

IDSAudioSource::~IDSAudioSource() {
    if (cachedBuffer)
        cachedBuffer->Release();
}

uint IDSAudioSource::DurationMs() const {
    const ULONGLONG length = format.byteLength;
    return static_cast<uint>(length * Format::MillisecondsPerSecond / format.BytesPerSecond());
}
