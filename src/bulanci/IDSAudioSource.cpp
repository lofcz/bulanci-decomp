#include "IDSAudioSource.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"

CDSClassRegistry audioSourceInterface(IDSAudioSource::InterfaceId);

CDSClassRegistry* IDSAudioSource::GetInterfaceTypeInfo() {
    return &audioSourceInterface;
}

IDSAudioSource::~IDSAudioSource() {
    if (cachedBuffer)
        cachedBuffer->Release();
}

uint IDSAudioSource::DurationMs() const {
    return static_cast<uint>(format.byteLength * 1000ULL / format.BytesPerSecond());
}
