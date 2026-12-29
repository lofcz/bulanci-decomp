#include "IDSAudioSource.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
// !PROLOGUE END

// !FUNC 0x0047d870 BEGIN
CDSClassRegistry audioSourceInterface(IDSAudioSource::InterfaceId);
// !FUNC 0x0047d870 END

// !FUNC 0x0047ec60 BEGIN
// !FUNC 0x0047ec60 END

// !FUNC 0x0041a510 BEGIN
CDSClassRegistry* IDSAudioSource::GetInterfaceTypeInfo() {
    return &audioSourceInterface;
}
// !FUNC 0x0041a510 END

// !FUNC 0x00439fe0 BEGIN
IDSAudioSource::~IDSAudioSource() {
    if (cachedBuffer)
        cachedBuffer->Release();
}
// !FUNC 0x00439fe0 END

// !FUNC 0x0043a000 BEGIN
uint IDSAudioSource::DurationMs() const {
    return static_cast<uint>(format.byteLength * 1000ULL / format.BytesPerSecond());
}
// !FUNC 0x0043a000 END
