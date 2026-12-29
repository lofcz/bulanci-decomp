#include "CDSGZipStream.h"
#include "CDSFileStream.h"
#include "CDSEasyMemStream.h"
#include "CDSStreamStorage.h"
#include "CDSStrmResInfo.h"
#include "CDSScript.h"
#include <stdlib.h>
#include <string.h>

// Check complete reads, independently positioned clones and the block writer.
extern "C" int __cdecl printf(const char*, ...);
extern "C" unsigned long __cdecl adler32(unsigned long, const uchar*, uint);

static void printText(int value) {
    const wchar_t* text = reinterpret_cast<const wchar_t*>(value);
    do {
        printf(" %u", uint(*text));
    } while (*text++);
}

static void checkLevels(CDSGZipStream* source) {
    source->Seek(0, IDSStream::SeekFromStart);
    CDSStreamStorage storage(source);
    LONGLONG start = source->TellPosition();
    for (int i = 0; i < storage.GetCount(); ++i) {
        CDSStrmResInfo* info = storage.GetEntry(i);
        if (info->GetClassId() != 0x7ea)
            continue;
        // The metadata export uses only CDSScript opcodes. Read its stream
        // without linking gameplay into the standalone fixture.
        LONGLONG offset = start + info->GetStreamOffset() + sizeof(uint);
        CDSFilterStream slice(source, offset, offset + info->GetPayloadSize());
        CDSScript script;
        script.Deserialize(&slice);
        if (slice.TellPosition() != info->GetPayloadSize())
            abort();
        for (int language = 0; language <= 1; ++language) {
            int result = script.CallExport(0, 1, &language);
            printf("%u %d %d %d", info->GetResourceId(), language, result, script.GetGlobalVar(1));
            printText(script.GetGlobalVar(0));
            printText(script.GetGlobalVar(2));
            printf("\n");
        }
    }
}

void checkExternalLevels(const wchar_t* path) {
    CDSFileStream file(path, 0x11);
    CDSGZipStream gzip(&file, false);
    checkLevels(&gzip);
}

static void checkArchive(int archiveOffset) {
    CDSFileStream file(L"bulanci.exe", 0x11);
    file.Seek(archiveOffset, 0);
    CDSHeapBuffer decoded;
    CDSReference<CDSGZipStream> survivor;
    int size;
    {
        CDSGZipStream gzip(&file, false);
        size = int(gzip.GetSize());
        printf("%d %d %d", file.GetReferenceCount(), size, int(gzip.TellPosition()));
        {
            CDSStreamStorage storage(&gzip);
            int count = storage.GetCount();
            printf(" %d %d %d %u %u", gzip.GetReferenceCount(), count, int(gzip.TellPosition()),
                   storage.GetEntry(0)->GetResourceId(), storage.GetEntry(count - 1)->GetResourceId());
            for (int i = 0; i < count; ++i) {
                CDSStrmResInfo* entry = storage.GetEntry(i);
                if (storage.GetInfo(entry->GetResourceId()) != entry)
                    abort();
            }
        }
        CDSReference<CDSGZipStream> copy(static_cast<CDSGZipStream*>(gzip.Clone()));
        uchar sample[64];
        copy->Seek(32752, IDSStream::SeekFromStart);
        copy->ReadBytes(sample, sizeof(sample));
        printf(" %d %u %d %d", gzip.GetReferenceCount(), adler32(1, sample, sizeof(sample)),
               int(copy->TellPosition()), int(gzip.TellPosition()));
        copy->Seek(sizeof(sample), IDSStream::SeekFromEnd);
        copy->ReadBytes(sample, sizeof(sample));
        printf(" %u %d", adler32(1, sample, sizeof(sample)), int(copy->TellPosition()));
        survivor = static_cast<CDSGZipStream*>(copy->Clone());
        gzip.Seek(0, IDSStream::SeekFromStart);
        decoded.allocate(size);
        gzip.ReadBytes(decoded.get(), size);
        printf(" %u %d %d", adler32(1, decoded.get(), size), int(gzip.TellPosition()),
               int(file.TellPosition()) - archiveOffset);
    }
    printf(" %d\n", file.GetReferenceCount());
    file.Close();
    for (int i = 0; i < size; i += 32768)
        printf("%u ", adler32(1, decoded.get() + i, size - i < 32768 ? size - i : 32768));
    printf("\n");

    // Both parent streams and the original file have closed. The clone
    // still owns its file handle and a reference to the shared block index.
    uchar sample[64];
    printf("%d %d %d", survivor->GetReferenceCount(), int(survivor->TellPosition()), int(survivor->GetSize()));
    survivor->Seek(65536 - 32, IDSStream::SeekFromCurrent);
    survivor->ReadBytes(sample, sizeof(sample));
    printf(" %u %d", adler32(1, sample, sizeof(sample)), int(survivor->TellPosition()));
    survivor->Seek(-128, IDSStream::SeekFromCurrent);
    survivor->ReadBytes(sample, sizeof(sample));
    printf(" %u %d\n", adler32(1, sample, sizeof(sample)), int(survivor->TellPosition()));
    checkLevels(survivor);
}

static void checkWrite(const uchar* data, uint length) {
    CDSEasyMemStream memory(0x1000, 0x800);
    {
        CDSGZipStream gzip(&memory, true);
        gzip.WriteBytes(data, length < 17 ? length : 17);
        if (length > 17)
            gzip.WriteBytes(data + 17, length - 17);
        printf("%d %d %d", memory.GetReferenceCount(), int(gzip.TellPosition()), int(gzip.GetSize()));
        gzip.Close();
        int size = int(memory.GetSize());
        printf(" %d %d %u", memory.GetReferenceCount(), size, adler32(1, memory.GetBuffer(), size));
    }
    memory.Seek(0, 0);
    {
        CDSGZipStream gzip(&memory, false);
        CDSHeapBuffer decoded(length ? length : 1);
        gzip.ReadBytes(decoded.get(), length);
        if (memcmp(data, decoded.get(), length))
            abort();
        printf(" %u %d", adler32(1, decoded.get(), length), int(gzip.TellPosition()));
    }
    printf(" %d\n", memory.GetReferenceCount());
}

void checkGZipStreams(int archiveOffset, const uint* lengths, uint count) {
    checkArchive(archiveOffset);
    CDSFileStream sample(L"sample.bin", 0x11);
    uint size = uint(sample.GetSize());
    CDSHeapBuffer data(size);
    sample.ReadBytes(data.get(), size);
    for (uint i = 0; i < count; ++i) {
        if (lengths[i] > size)
            abort();
        checkWrite(data.get(), lengths[i]);
    }
}
