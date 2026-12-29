#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CBulanci.h"
#include "CDSAudioBankSample.h"
#include "CDSException.h"
#include "CDSHeapBuffer.h"
#include "IDSStorage.h"

extern CDSDirectSound* currentSound;
extern CDSClassRegistry audioSourceInterface;

// !FUNC 0x0047c4b0 BEGIN
ClassRegEntry audioBankClass(67, &DAT_004b7bfc, CDSAudioBank::Create);
// !FUNC 0x0047c4b0 END

// !FUNC 0x0047e550 BEGIN
// Compiler-generated exit callback for audioBankClass.
// !FUNC 0x0047e550 END

// !FUNC 0x0047c4e0 BEGIN
CDSInterfaceLink audioBankReferenced(&audioBankClass, &DAT_004b7c20,
    CastClassInterface<CDSAudioBank, IDSReferenced>);
// !FUNC 0x0047c4e0 END

// !FUNC 0x0047e560 BEGIN
// Compiler-generated exit callback for audioBankReferenced.
// !FUNC 0x0047e560 END

// !FUNC 0x0047c510 BEGIN
CDSInterfaceLink audioBankResource(&audioBankClass, &DAT_004b7f04,
    CastClassInterface<CDSAudioBank, IDSResource>);
// !FUNC 0x0047c510 END

// !FUNC 0x0047e570 BEGIN
// Compiler-generated exit callback for audioBankResource.
// !FUNC 0x0047e570 END

// !FUNC 0x0047c540 BEGIN
CDSInterfaceLink audioBankStreamable(&audioBankClass, &DAT_004b7cd8,
    CastClassInterface<CDSAudioBank, IDSStreamable>);
// !FUNC 0x0047c540 END

// !FUNC 0x0047e580 BEGIN
// Compiler-generated exit callback for audioBankStreamable.
// !FUNC 0x0047e580 END

// !FUNC 0x00422430 BEGIN
/* 422430-42246B 0003B */
CDSAudioPlayer* CDSAudioBank::TriggerBankSample(uint channel, CDSAudioBank* bank, int index, int pan, IDSEventHandler* receiver, bool preload) {
    if (!bank)
        bank = static_cast<CBulanci*>(DAT_004b3b88)->cachedResource.value;
    IDSAudioSource* sample = static_cast<IDSAudioSource*>(bank->samples.entries[index]);
    return CDSAudioPlayer::Create(channel, sample, pan, receiver, preload);
}
// !FUNC 0x00422430 END

// !FUNC 0x00429240 BEGIN
/* 429240-429276 00036 */
void CDSAudioBank::ReleaseSampleSlots() {
    uint i = samples.count;
    while (i) {
        IDSAudioSource* sample = static_cast<IDSAudioSource*>(samples.entries[--i]);
        if (sample)
            sample->ReleaseObject();
    }
    samples.CDSPtrSlotVec_Resize(0);
}
// !FUNC 0x00429240 END

// !FUNC 0x004292f0 BEGIN
/* 4292F0-4292F6 00006 */
char** CDSAudioBank::GetObjectClassTable() {
    return reinterpret_cast<char**>(&audioBankClass);
}
// !FUNC 0x004292f0 END

// !FUNC 0x00429310 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00429310 END

// !FUNC 0x00429320 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00429320 END

// !FUNC 0x00429330 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00429330 END

// !FUNC 0x004293e0 BEGIN
/* 4293E0-429468 00088 */
CDSAudioBank::~CDSAudioBank() {
    ReleaseSampleSlots();
}
// !FUNC 0x004293e0 END

struct CDSAudioBank::SampleReader {
    CDSStreamReference<IDSAudioSource> source;
    void* cursor;

    explicit SampleReader(IDSAudioSource* audio) {
        source = audio;
        audio->AddRef();
        cursor = source->Open();
    }

    // !FUNC 0x00429280 BEGIN
    ~SampleReader() { source->Close(cursor); }
    // !FUNC 0x00429280 END
};

// !FUNC 0x00429600 BEGIN
/* 429600-429875 00275 */
void CDSAudioBank::Deserialize(IDSStream* stream) {
    ReleaseSampleSlots();
    CDSStreamReference<IDSAudioSource> source;
    try {
        uint key;
        stream->ReadBytes(&key, sizeof(key));
        IDSStorage* storage = info ? info->owner : 0;
        CDSRegisteredObject* object = storage->GetResource(key, 0);
        if (object)
            source = static_cast<IDSAudioSource*>(object->CheckedCast(audioSourceInterface.id));

        uint skip;
        int count;
        stream->ReadBytes(&skip, sizeof(skip));
        stream->ReadBytes(&count, sizeof(count));
        longlong start = stream->TellPosition();
        samples.CDSPtrSlotVec_Resize(count);
        for (int i = 0; i < count; ++i)
            samples.entries[i] = 0;

        SampleReader reader(source);
        if (skip && currentSound->HasAudioDevice()) {
            skip = source->format.rate * skip / 22050;
            CDSHeapBuffer discard(skip);
            source->Read(&reader.cursor, discard.get(), skip);
        }
        stream->Seek(start, 0);
        for (int i = 0; i < count; ++i) {
            uint bytes;
            stream->ReadBytes(&bytes, sizeof(bytes));
            bytes = source->format.rate * bytes / 22050;
            longlong resume = stream->TellPosition();
            IDSAudioSource* sample = new CDSAudioBankSample(source, &reader.cursor, bytes);
            samples.entries[i] = sample;
            stream->Seek(resume, 0);
        }
    } catch (CDSException*) {
        if (source)
            ReleaseSampleSlots();
        throw;
    }
}
// !FUNC 0x00429600 END

// !FUNC 0x00429470 BEGIN
/* 429470-4294AF 0003F */
void* __cdecl CDSAudioBank::Create() {
    return new CDSAudioBank;
}
// !FUNC 0x00429470 END

// !FUNC 0x004294b0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x004294b0 END

// !FUNC 0x00422310 BEGIN
/* 422310-4223B4 000A4 */
CDSAudioPlayer* CDSAudioPlayer::Create(uint channel, IDSAudioSource* source, int pan, IDSEventHandler* receiver, bool preload) {
    uint flags = 0;
    if (pan || channel == 1)
        flags |= 0x40;
    if (preload)
        flags |= 2;
    CDSAudioPlayer* player = new CDSAudioPlayer;
    player->CDSAudioPlayer_Init(source, flags, receiver, channel);
    if (pan)
        player->SetPan(pan);
    return player;
}
// !FUNC 0x00422310 END

