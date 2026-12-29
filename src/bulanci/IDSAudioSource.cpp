#include "IDSAudioSource.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"

CDSClassRegistry IDSAudioSource::interfaceInfo(InterfaceId);

CDSClassRegistry* IDSAudioSource::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

IDSAudioSource::~IDSAudioSource() {
    if (cachedBuffer)
        cachedBuffer->Release();
}

uint IDSAudioSource::DurationMs() const {
    const ULONGLONG length = format.byteLength;
    return static_cast<uint>(length * Format::MillisecondsPerSecond / format.BytesPerSecond());
}
