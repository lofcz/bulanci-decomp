#include "CDSWav.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
STATIC_ASSERT(sizeof(IDSAudioSource) == 0x14);
// !PROLOGUE END

// !FUNC 0x0047d870 BEGIN
CDSClassRegistry DAT_004b83c0(15); // IDSAudioSource
// !FUNC 0x0047d870 END

// !FUNC 0x0047ec60 BEGIN
// VC8 generates the exit callback for DAT_004b83c0.
// !FUNC 0x0047ec60 END

// !FUNC 0x0041a510 BEGIN
/* 41A510-41A516 00006 */
CDSClassRegistry* IDSAudioSource::GetInterfaceTypeInfo() {
    return &DAT_004b83c0;
}
// !FUNC 0x0041a510 END

// !FUNC 0x00439fe0 BEGIN
/* 439FE0-439FF2 00012 */
IDSAudioSource::~IDSAudioSource() {
    if (deviceBuffer)
        deviceBuffer->Release();
}
// !FUNC 0x00439fe0 END

// !FUNC 0x0043a000 BEGIN
/* 43A000-43A029 00029 */
uint IDSAudioSource::DurationMs() const {
    uint bytesPerSecond = (format.bitsPerSample >> 3) * format.channels * format.rate;
    return static_cast<uint>(static_cast<ulonglong>(format.length) * 1000 / bytesPerSecond);
}
// !FUNC 0x0043a000 END
