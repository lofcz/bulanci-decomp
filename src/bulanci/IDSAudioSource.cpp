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
    return static_cast<uint>(format.byteLength * 1000ULL / format.BytesPerSecond());
}
