#include "CDSAudioBankSample.h"
#include "CDSClassRegistry.h"

#include "CDSDirectSound.h"
#include "Runtime.h"
STATIC_ASSERT(sizeof(CDSAudioBankSample) == 0x24);

// !FUNC 0x0047c420 BEGIN
ClassRegEntry audioBankSampleClass(0x44, &DAT_004b7bfc, CDSAudioBankSample::CreateObject);
// !FUNC 0x0047c420 END

// !FUNC 0x0047e520 BEGIN
// Compiler-generated exit callback for audioBankSampleClass.
// !FUNC 0x0047e520 END

// !FUNC 0x0047c450 BEGIN
CDSInterfaceLink audioBankSampleSource(&audioBankSampleClass, &DAT_004b83c0,
    CastClassInterface<CDSAudioBankSample, IDSAudioSource>);
// !FUNC 0x0047c450 END

// !FUNC 0x0047e530 BEGIN
// Compiler-generated exit callback for audioBankSampleSource.
// !FUNC 0x0047e530 END

// !FUNC 0x0047c480 BEGIN
CDSInterfaceLink audioBankSampleReferenced(&audioBankSampleClass, &DAT_004b7c20,
    CastClassInterface<CDSAudioBankSample, IDSReferenced>);
// !FUNC 0x0047c480 END

// !FUNC 0x0047e540 BEGIN
// Compiler-generated exit callback for audioBankSampleReferenced.
// !FUNC 0x0047e540 END

// !FUNC 0x004291d0 BEGIN
void CDSAudioBankSample::Read(void** handle, void* output, uint size) {
    if (!output)
        return;
    uint& offset = *reinterpret_cast<uint*>(handle);
    uchar* destination = static_cast<uchar*>(output);
    while (size) {
        uint chunk = format.length - offset;
        if (chunk > size)
            chunk = size;
        if (chunk) {
            Runtime::MSVCRT::_memcpy(destination, buffer.samples + offset, chunk);
            destination += chunk;
            offset += chunk;
            size -= chunk;
        }
        if (offset >= format.length)
            offset = 0;
    }
}
// !FUNC 0x004291d0 END

// !FUNC 0x00429340 BEGIN
/* 429340-429346 00006 */
char** CDSAudioBankSample::GetObjectClassTable() {
    return reinterpret_cast<char**>(&audioBankSampleClass);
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

// !FUNC 0x004294d0 BEGIN
void* CDSAudioBankSample::CreateObject() {
    return new CDSAudioBankSample;
}
// !FUNC 0x004294d0 END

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

