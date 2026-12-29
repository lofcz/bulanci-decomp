#include "CDSWav.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include "CDSEasyMemStream.h"
#include "IDSStream.h"
STATIC_ASSERT(sizeof(IDSAudioSource) == 0x14);
STATIC_ASSERT(sizeof(CDSWav) == 0x30);
// !PROLOGUE END

// !FUNC 0x0041a510 BEGIN
/* 41A510-41A516 00006 */
uchar* IDSAudioSource::GetInterfaceTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b83c0);
}
// !FUNC 0x0041a510 END

// !FUNC 0x0041a520 BEGIN
/* 41A520-41A526 00006 */
char** CDSWav::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b8410);
}
// !FUNC 0x0041a520 END

// !FUNC 0x00433040 BEGIN
/* 433040-433069 00029 */
void CDSWav::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00433040 END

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

// !FUNC 0x0043b950 BEGIN
/* 43B950-43B953 00003 */
void* CDSWav::Open() {
    return 0;
}
// !FUNC 0x0043b950 END

// !FUNC 0x0043b960 BEGIN
/* 43B960-43B9E7 00087 */
void CDSWav::Read(void** handle, void* buffer, uint size) {
    if (!buffer)
        return;
    uint& offset = *reinterpret_cast<uint*>(handle);
    uchar* destination = static_cast<uchar*>(buffer);
    while (size) {
        uint chunk = format.length - offset;
        if (size <= chunk)
            chunk = size;
        if (chunk) {
            source->Seek(sourceOffset + offset, 0);
            source->ReadBytes(destination, chunk);
            offset += chunk;
            destination += chunk;
            size -= chunk;
        }
        if (offset >= format.length)
            offset = 0;
    }
}
// !FUNC 0x0043b960 END

// !FUNC 0x0043ba30 BEGIN
/* 43BA30-43BA99 00069 */
void CDSWav::GetSourceInfo() {
    CDSObject* owner = source->GetOwner();
    ClassRegEntry* type = reinterpret_cast<ClassRegEntry*>(owner->objectVtable->getClassTable(owner));
    if (type->id == 0x27)
        return;

    CDSDirectSound* sound = *reinterpret_cast<CDSDirectSound**>(&DAT_004b84bc);
    if (!sound->HasAudioDevice())
        return;

    IDSStream* copy = source->CreateFromSlice(sourceOffset, format.length);
    if (source)
        source->ReleaseObject();
    source = copy;
    sourceOffset = 0;
}
// !FUNC 0x0043ba30 END



