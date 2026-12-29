#include "CDSAudioBankSample.h"

#include "CDSDirectSound.h"
STATIC_ASSERT(sizeof(CDSAudioBankSample) == 0x24);


// !FUNC 0x00429340 BEGIN
/* 429340-429346 00006 */
char** CDSAudioBankSample::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3ab4);
}
// !FUNC 0x00429340 END

// !FUNC 0x00429350 BEGIN
/* 429350-429358 00008 */
// Implicit destructor and interface adjustments.
// !FUNC 0x00429350 END

// !FUNC 0x00429360 BEGIN
/* 429360-429368 00008 */
// Implicit destructor and interface adjustments.
// !FUNC 0x00429360 END

// !FUNC 0x00429370 BEGIN
/* 429370-4293E0 00070 */
// Implicit destructor and interface adjustments.
// !FUNC 0x00429370 END

// !FUNC 0x00429510 BEGIN
/* 429510-42952E 0001E */
// Implicit destructor and interface adjustments.
// !FUNC 0x00429510 END

// !FUNC 0x00429530 BEGIN
/* 429530-4295FC 000CC */
CDSAudioBankSample::CDSAudioBankSample(IDSAudioSource* source, void** cursor, uint bytes) {
    format = source->format;
    format.length = bytes;
    if ((*reinterpret_cast<CDSDirectSound**>(&DAT_004b84bc))->HasAudioDevice())
        buffer.Allocate(bytes);
    source->Read(cursor, buffer.samples, bytes);
}
// !FUNC 0x00429530 END

