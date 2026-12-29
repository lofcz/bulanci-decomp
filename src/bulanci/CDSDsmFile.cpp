#include "CDSDsmFile.h"

// !PROLOGUE BEGIN
#include "CDSQueueStream.h"
#include "CDSJpegImage.h"
#include "CDSException.h"
#include "_Globals.h"

inline void CDSDsmFile::SetSource(IDSStream* stream) {
    stream->AddRef();
    if (source)
        source->ReleaseObject();
    source = stream;
}
// !PROLOGUE END

// !FUNC 0x0047c300 BEGIN
/* 47C300-47C322 00022 */
ClassRegEntry dsmClass(0x4c, reinterpret_cast<ClassRegEntry*>(&DAT_004b7bfc), CDSDsmFile::CreateObject);
// !FUNC 0x0047c300 END

// !FUNC 0x0047e4c0 BEGIN
/* 47E4C0-47E4C1 00001 */
// Compiler-generated exit callback for dsmClass.
// !FUNC 0x0047e4c0 END

// !FUNC 0x0047c330 BEGIN
/* 47C330-47C355 00025 */
CDSInterfaceLink dsmVideoSource(&dsmClass, reinterpret_cast<CDSClassRegistry*>(&DAT_004b836c),
    CastClassInterface<CDSDsmFile, IDSVideoSource>);
// !FUNC 0x0047c330 END

// !FUNC 0x0047e4d0 BEGIN
/* 47E4D0-47E4D1 00001 */
// Compiler-generated exit callback for dsmVideoSource.
// !FUNC 0x0047e4d0 END

// !FUNC 0x0042fd30 BEGIN
/* 42FD30-42FD3F 0000F */
// CastClassInterface specialization for IDSVideoSource.
// !FUNC 0x0042fd30 END

// !FUNC 0x0047c360 BEGIN
/* 47C360-47C385 00025 */
CDSInterfaceLink dsmAudioSource(&dsmClass, reinterpret_cast<CDSClassRegistry*>(&DAT_004b83c0),
    CastClassInterface<CDSDsmFile, IDSAudioSource>);
// !FUNC 0x0047c360 END

// !FUNC 0x0047e4e0 BEGIN
/* 47E4E0-47E4E1 00001 */
// Compiler-generated exit callback for dsmAudioSource.
// !FUNC 0x0047e4e0 END

// !FUNC 0x00432720 BEGIN
/* 432720-43272F 0000F */
// CastClassInterface specialization for IDSAudioSource.
// !FUNC 0x00432720 END

// !FUNC 0x0047c390 BEGIN
/* 47C390-47C3B5 00025 */
CDSInterfaceLink dsmReferenced(&dsmClass, reinterpret_cast<CDSClassRegistry*>(&DAT_004b7c20),
    CastClassInterface<CDSDsmFile, IDSReferenced>);
// !FUNC 0x0047c390 END

// !FUNC 0x0047e4f0 BEGIN
/* 47E4F0-47E4F1 00001 */
// Compiler-generated exit callback for dsmReferenced.
// !FUNC 0x0047e4f0 END

// !FUNC 0x00428980 BEGIN
/* 428980-42898F 0000F */
// CastClassInterface specialization for IDSReferenced.
// !FUNC 0x00428980 END

// !FUNC 0x0047c3c0 BEGIN
/* 47C3C0-47C3E5 00025 */
CDSInterfaceLink dsmStreamable(&dsmClass, reinterpret_cast<CDSClassRegistry*>(&DAT_004b7cd8),
    CastClassInterface<CDSDsmFile, IDSStreamable>);
// !FUNC 0x0047c3c0 END

// !FUNC 0x0047e500 BEGIN
/* 47E500-47E501 00001 */
// Compiler-generated exit callback for dsmStreamable.
// !FUNC 0x0047e500 END

// !FUNC 0x00428990 BEGIN
/* 428990-42899F 0000F */
// CastClassInterface specialization for IDSStreamable.
// !FUNC 0x00428990 END

// !FUNC 0x0047c3f0 BEGIN
/* 47C3F0-47C415 00025 */
CDSInterfaceLink dsmResource(&dsmClass, reinterpret_cast<CDSClassRegistry*>(&DAT_004b7f04),
    CastClassInterface<CDSDsmFile, IDSResource>);
// !FUNC 0x0047c3f0 END

// !FUNC 0x0047e510 BEGIN
/* 47E510-47E511 00001 */
// Compiler-generated exit callback for dsmResource.
// !FUNC 0x0047e510 END

// !FUNC 0x00432ea0 BEGIN
/* 432EA0-432EAF 0000F */
// CastClassInterface specialization for IDSResource.
// !FUNC 0x00432ea0 END

// !FUNC 0x00428ad0 BEGIN
/* 428AD0-428C3D 0016D */
void CDSDsmFile::Read(void** handle, void* buffer, uint size) {
    Cursor* cursor = static_cast<Cursor*>(*handle);
    source->Seek(start + cursor->offset, 0);
    // Q14: Declare the output pointer after the byte count.
    uint done = 0;
    uchar* bytes = static_cast<uchar*>(buffer);
    while (done < size) {
        if (cursor->audioRemaining) {
            uint chunk = cursor->audioRemaining > size - done ? size - done : cursor->audioRemaining;
            if (bytes)
                source->ReadBytes(bytes + done, chunk);
            else
                source->Seek(chunk, 1);
            done += chunk;
            cursor->offset += chunk;
            cursor->audioRemaining -= chunk;
        }
        if (!cursor->audioRemaining) {
            if (cursor->offset == streamSize) {
                cursor->offset = HeaderSize;
                source->Seek(start + HeaderSize, 0);
            }
            int length;
            source->ReadBytes(&length, sizeof(length));
            cursor->offset += sizeof(length) + length;
            cursor->queue.Lock();
            try {
                cursor->queue.Write(&length, sizeof(length));
                IDSStream* input = source;
                cursor->queue.AppendStream(input, length);
                cursor->queue.Unlock();
            } catch (CDSException*) {
                cursor->queue.Unlock();
                throw;
            }
            ++cursor->pendingFrames;
            source->ReadBytes(&cursor->audioRemaining, sizeof(cursor->audioRemaining));
            cursor->offset += sizeof(cursor->audioRemaining);
        }
    }
}
// !FUNC 0x00428ad0 END

// !FUNC 0x00428c40 BEGIN
/* 428C40-428D25 000E5 */
void CDSDsmFile::DecodeFrame(uint* cursor, IDSImage* image) {
    Cursor* reader = reinterpret_cast<Cursor*>(*cursor);
    while (!reader->pendingFrames) {}
    --reader->pendingFrames;
    reader->queue.Lock();
    try {
        int size;
        reader->queue.Read(&size, sizeof(size));
        CDSQueueStream frame(&reader->queue, size, 0);
        CDSJpegImage::DecompressToImage(&frame, size, image);
        frame.Close();
        reader->queue.Skip(size);
        reader->queue.Unlock();
    } catch (CDSException*) {
        reader->queue.Unlock();
        throw;
    }
    image->NotifyDirtyAll();
}
// !FUNC 0x00428c40 END

// !FUNC 0x00428d40 BEGIN
/* 428D40-428D94 00054 */
CDSDsmFile::CDSDsmFile() {}
// !FUNC 0x00428d40 END

// !FUNC 0x00428db0 BEGIN
/* 428DB0-428DB6 00006 */
char** CDSDsmFile::GetObjectClassTable() {
    return reinterpret_cast<char**>(&dsmClass);
}
// !FUNC 0x00428db0 END

// !FUNC 0x00428dc0 BEGIN
/* 428DC0-428DC8 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428dc0 END

// !FUNC 0x00428de0 BEGIN
/* 428DE0-428DE8 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428de0 END

// !FUNC 0x00428df0 BEGIN
/* 428DF0-428DF8 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428df0 END

// !FUNC 0x00428e00 BEGIN
/* 428E00-428E08 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428e00 END

// !FUNC 0x00428e10 BEGIN
/* 428E10-428E18 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428e10 END

// !FUNC 0x00428e20 BEGIN
/* 428E20-428E28 00008 */
// Generated GetOwner adjustment for the audio interface.
// !FUNC 0x00428e20 END

// !FUNC 0x00428e30 BEGIN
/* 428E30-428E38 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428e30 END

// !FUNC 0x00428e40 BEGIN
/* 428E40-428E69 00029 */
void CDSDsmFile::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00428e40 END

// !FUNC 0x00428e70 BEGIN
/* 428E70-428E78 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428e70 END

// !FUNC 0x00428e80 BEGIN
/* 428E80-428E88 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428e80 END

// !FUNC 0x00428e90 BEGIN
/* 428E90-428E98 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428e90 END

// !FUNC 0x00428ea0 BEGIN
/* 428EA0-428EA8 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428ea0 END

// !FUNC 0x00428eb0 BEGIN
/* 428EB0-428EB8 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00428eb0 END

// !FUNC 0x00428ec0 BEGIN
/* 428EC0-428F77 000B7 */
CDSDsmFile::~CDSDsmFile() {}
// !FUNC 0x00428ec0 END

// !FUNC 0x00428f80 BEGIN
/* 428F80-428FE4 00064 */
void CDSDsmFile::Deserialize(IDSStream* stream) {
    SetSource(stream);
    start = source->TellPosition();
    source->ReadBytes(&streamSize, sizeof(streamSize));
    source->ReadBytes(&dimensions, sizeof(dimensions) + sizeof(IDSVideoSource::format)
                      + sizeof(durationMs) + sizeof(frameCount));
    source->ReadBytes(&this->IDSAudioSource::format, sizeof(IDSAudioSource::format));
}
// !FUNC 0x00428f80 END

// !FUNC 0x00428ff0 BEGIN
/* 428FF0-429040 00050 */
void CDSDsmFile::ReleaseHandle(Cursor* cursor, uchar user) {
    cursor->users &= ~user;
    if (!(cursor->users & (Audio | Video))) {
        int index = cursors.IndexOf(cursor);
        if (index >= 0)
            cursors.RemoveRange(index, 1);
        delete cursor;
    }
}
// !FUNC 0x00428ff0 END

// !FUNC 0x00429040 BEGIN
/* 429040-429058 00018 */
void* CDSDsmFile::CreateObject() {
    return new CDSDsmFile;
}
// !FUNC 0x00429040 END

// !FUNC 0x00429060 BEGIN
/* 429060-42907E 0001E */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00429060 END

// !FUNC 0x00429080 BEGIN
/* 429080-429092 00012 */
void CDSDsmFile::Close(void* handle) {
    ReleaseHandle(static_cast<Cursor*>(handle), Audio);
}
// !FUNC 0x00429080 END

// !FUNC 0x004290a0 BEGIN
/* 4290A0-4290B2 00012 */
void CDSDsmFile::ReleaseCursor(uint cursor) {
    ReleaseHandle(reinterpret_cast<Cursor*>(cursor), Video);
}
// !FUNC 0x004290a0 END

// !FUNC 0x004290c0 BEGIN
/* 4290C0-42918E 000CE */
CDSDsmFile::Cursor* CDSDsmFile::AcquireHandle(uchar user) {
    if (cursors.size > 0) {
        Cursor* last = static_cast<Cursor*>(cursors.entries[cursors.size - 1]);
        if (!(last->users & user)) {
            last->users |= user;
            return last;
        }
    }
    Cursor* cursor = new Cursor;
    cursor->users = user;
    cursor->offset = HeaderSize;
    cursor->queue.Configure(1024 * 1024, 512 * 1024, true);
    cursor->pendingFrames = 0;
    cursors.Insert(cursor, NULL, true);
    return cursor;
}
// !FUNC 0x004290c0 END

// !FUNC 0x00429190 BEGIN
/* 429190-4291A2 00012 */
void* CDSDsmFile::Open() {
    Cursor* cursor = AcquireHandle(Audio);
    cursor->audioRemaining = 0;
    return cursor;
}
// !FUNC 0x00429190 END

// !FUNC 0x004291b0 BEGIN
/* 4291B0-4291BB 0000B */
uint CDSDsmFile::CreateCursor() {
    return reinterpret_cast<uint>(AcquireHandle(Video));
}
// !FUNC 0x004291b0 END

// !FUNC 0x00433010 BEGIN
/* 433010-433018 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00433010 END

// !FUNC 0x00439ac0 BEGIN
/* 439AC0-439B3A 0007A */
IDSImage* CDSDsmFile::CreateBoundClone() {
    return new CDSImage(dimensions, IDSVideoSource::format, true);
}
// !FUNC 0x00439ac0 END
