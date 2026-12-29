#include "CDSWav.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
STATIC_ASSERT(sizeof(IDSAudioSource) == 0x14);
// !PROLOGUE END

// !FUNC 0x0047d870 BEGIN
CDSClassRegistry DAT_004b83c0(IDSAudioSource::InterfaceId);
// !FUNC 0x0047d870 END

// !FUNC 0x0047ec60 BEGIN
// !FUNC 0x0047ec60 END

// !FUNC 0x0041a510 BEGIN
CDSClassRegistry* IDSAudioSource::GetInterfaceTypeInfo() {
    return &DAT_004b83c0;
}
// !FUNC 0x0041a510 END

// !FUNC 0x00439fe0 BEGIN
IDSAudioSource::~IDSAudioSource() {
    if (deviceBuffer)
        deviceBuffer->Release();
}
// !FUNC 0x00439fe0 END

// !FUNC 0x0043a000 BEGIN
uint IDSAudioSource::DurationMs() const {
    return static_cast<uint>(format.length * 1000ULL / format.BytesPerSecond());
}
// !FUNC 0x0043a000 END
