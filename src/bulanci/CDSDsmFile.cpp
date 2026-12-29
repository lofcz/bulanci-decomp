#include "CDSDsmFile.h"

// !PROLOGUE BEGIN
#include "CDSQueueStream.h"
#include "CDSJpegImage.h"
#include "CDSException.h"
// !PROLOGUE END

// !FUNC 0x0047c300 BEGIN
ClassRegEntry dsmClass(CDSDsmFile::ClassId, &objectClass, CDSDsmFile::CreateObject);
// !FUNC 0x0047c300 END

// !FUNC 0x0047e4c0 BEGIN
// !FUNC 0x0047e4c0 END

// !FUNC 0x0047c330 BEGIN
CDSInterfaceLink dsmVideoSource(&dsmClass, &videoSourceInterface,
    CastClassInterface<CDSDsmFile, IDSVideoSource>);
// !FUNC 0x0047c330 END

// !FUNC 0x0047e4d0 BEGIN
// !FUNC 0x0047e4d0 END

// !FUNC 0x0042fd30 BEGIN
// !FUNC 0x0042fd30 END

// !FUNC 0x0047c360 BEGIN
CDSInterfaceLink dsmAudioSource(&dsmClass, &audioSourceInterface,
    CastClassInterface<CDSDsmFile, IDSAudioSource>);
// !FUNC 0x0047c360 END

// !FUNC 0x0047e4e0 BEGIN
// !FUNC 0x0047e4e0 END

// !FUNC 0x00432720 BEGIN
// !FUNC 0x00432720 END

// !FUNC 0x0047c390 BEGIN
CDSInterfaceLink dsmReferenced(&dsmClass, &referencedInterface,
    CastClassInterface<CDSDsmFile, IDSReferenced>);
// !FUNC 0x0047c390 END

// !FUNC 0x0047e4f0 BEGIN
// !FUNC 0x0047e4f0 END

// !FUNC 0x00428980 BEGIN
// !FUNC 0x00428980 END

// !FUNC 0x0047c3c0 BEGIN
CDSInterfaceLink dsmStreamable(&dsmClass, &streamableInterface,
    CastClassInterface<CDSDsmFile, IDSStreamable>);
// !FUNC 0x0047c3c0 END

// !FUNC 0x0047e500 BEGIN
// !FUNC 0x0047e500 END

// !FUNC 0x00428990 BEGIN
// !FUNC 0x00428990 END

// !FUNC 0x0047c3f0 BEGIN
CDSInterfaceLink dsmResource(&dsmClass, &resourceInterface,
    CastClassInterface<CDSDsmFile, IDSResource>);
// !FUNC 0x0047c3f0 END

// !FUNC 0x0047e510 BEGIN
// !FUNC 0x0047e510 END

// !FUNC 0x00432ea0 BEGIN
// !FUNC 0x00432ea0 END

// !FUNC 0x00428ad0 BEGIN
void CDSDsmFile::Read(void** handle, void* buffer, uint size) {
    Cursor* cursor = static_cast<Cursor*>(*handle);
    source->Seek(streamStart + cursor->offset, IDSStream::SeekFromStart);
    uint audioRead = 0;
    uchar* output = static_cast<uchar*>(buffer);
    while (audioRead < size) {
        if (cursor->audioRemaining) {
            const uint requested = size - audioRead;
            const uint audioBytes = cursor->audioRemaining > requested ? requested : cursor->audioRemaining;
            if (output)
                source->ReadBytes(output + audioRead, audioBytes);
            else
                source->Seek(audioBytes, IDSStream::SeekFromCurrent);
            audioRead += audioBytes;
            cursor->offset += audioBytes;
            cursor->audioRemaining -= audioBytes;
        }
        if (!cursor->audioRemaining) {
            if (cursor->offset == streamSize) {
                cursor->offset = HeaderSize;
                source->Seek(streamStart + HeaderSize, IDSStream::SeekFromStart);
            }
            int frameSize;
            source->ReadBytes(&frameSize, sizeof(frameSize));
            cursor->offset += sizeof(frameSize) + frameSize;
            cursor->videoFrames.Lock();
            try {
                cursor->videoFrames.Write(&frameSize, sizeof(frameSize));
                cursor->videoFrames.AppendStream(source, frameSize);
                cursor->videoFrames.Unlock();
            } catch (CDSException*) {
                cursor->videoFrames.Unlock();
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
void CDSDsmFile::DecodeFrame(uint* handle, IDSImage* image) {
    Cursor* cursor = reinterpret_cast<Cursor*>(*handle);
    while (!cursor->pendingFrames) {}
    --cursor->pendingFrames;
    cursor->videoFrames.Lock();
    try {
        int frameSize;
        cursor->videoFrames.Read(&frameSize, sizeof(frameSize));
        CDSQueueStream frame(&cursor->videoFrames, frameSize, 0);
        CDSJpegImage::DecompressToImage(&frame, frameSize, image);
        frame.Close();
        cursor->videoFrames.Skip(frameSize);
        cursor->videoFrames.Unlock();
    } catch (CDSException*) {
        cursor->videoFrames.Unlock();
        throw;
    }
    image->NotifyDirtyAll();
}
// !FUNC 0x00428c40 END

// !FUNC 0x00428d40 BEGIN
CDSDsmFile::CDSDsmFile() {}
// !FUNC 0x00428d40 END

// !FUNC 0x00428db0 BEGIN
ClassRegEntry* CDSDsmFile::GetObjectClassTable() {
    return &dsmClass;
}
// !FUNC 0x00428db0 END

// !FUNC 0x00428dc0 BEGIN
// !FUNC 0x00428dc0 END

// !FUNC 0x00428de0 BEGIN
// !FUNC 0x00428de0 END

// !FUNC 0x00428df0 BEGIN
// !FUNC 0x00428df0 END

// !FUNC 0x00428e00 BEGIN
// !FUNC 0x00428e00 END

// !FUNC 0x00428e10 BEGIN
// !FUNC 0x00428e10 END

// !FUNC 0x00428e20 BEGIN
// !FUNC 0x00428e20 END

// !FUNC 0x00428e30 BEGIN
// !FUNC 0x00428e30 END

// !FUNC 0x00428e40 BEGIN
void CDSDsmFile::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00428e40 END

// !FUNC 0x00428e70 BEGIN
// !FUNC 0x00428e70 END

// !FUNC 0x00428e80 BEGIN
// !FUNC 0x00428e80 END

// !FUNC 0x00428e90 BEGIN
// !FUNC 0x00428e90 END

// !FUNC 0x00428ea0 BEGIN
// !FUNC 0x00428ea0 END

// !FUNC 0x00428eb0 BEGIN
// !FUNC 0x00428eb0 END

// !FUNC 0x00428ec0 BEGIN
CDSDsmFile::~CDSDsmFile() {}
// !FUNC 0x00428ec0 END

// !FUNC 0x00428f80 BEGIN
void CDSDsmFile::Deserialize(IDSStream* stream) {
    stream->AddRef();
    source.Reset(stream);
    streamStart = source->TellPosition();
    source->ReadBytes(&streamSize, sizeof(streamSize));
    source->ReadBytes(&dimensions, VideoHeaderSize);
    source->ReadBytes(&this->IDSAudioSource::format, sizeof(IDSAudioSource::Format));
}
// !FUNC 0x00428f80 END

// !FUNC 0x00428ff0 BEGIN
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
void* CDSDsmFile::CreateObject() {
    return new CDSDsmFile;
}
// !FUNC 0x00429040 END

// !FUNC 0x00429060 BEGIN
// !FUNC 0x00429060 END

// !FUNC 0x00429080 BEGIN
void CDSDsmFile::Close(void* handle) {
    ReleaseHandle(static_cast<Cursor*>(handle), Audio);
}
// !FUNC 0x00429080 END

// !FUNC 0x004290a0 BEGIN
void CDSDsmFile::ReleaseCursor(uint cursor) {
    ReleaseHandle(reinterpret_cast<Cursor*>(cursor), Video);
}
// !FUNC 0x004290a0 END

// !FUNC 0x004290c0 BEGIN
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
    cursor->videoFrames.Configure(InitialQueueSize, QueueGrowth, true);
    cursor->pendingFrames = 0;
    cursors.Insert(cursor, NULL, true);
    return cursor;
}
// !FUNC 0x004290c0 END

// !FUNC 0x00429190 BEGIN
void* CDSDsmFile::Open() {
    Cursor* cursor = AcquireHandle(Audio);
    cursor->audioRemaining = 0;
    return cursor;
}
// !FUNC 0x00429190 END

// !FUNC 0x004291b0 BEGIN
uint CDSDsmFile::CreateCursor() {
    return reinterpret_cast<uint>(AcquireHandle(Video));
}
// !FUNC 0x004291b0 END

// !FUNC 0x00433010 BEGIN
// !FUNC 0x00433010 END

// !FUNC 0x00439ac0 BEGIN
IDSImage* CDSDsmFile::CreateBoundClone() {
    return new CDSImage(dimensions, IDSVideoSource::format, true);
}
// !FUNC 0x00439ac0 END
