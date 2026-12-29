#include "CDSDsmFile.h"
#include "CDSQueueStream.h"
#include "CDSJpegImage.h"
#include "CDSException.h"

ClassRegEntry CDSDsmFile::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSDsmFile::videoSourceLink(&classInfo, &IDSVideoSource::interfaceInfo,
    CastClassInterface<CDSDsmFile, IDSVideoSource>);

CDSInterfaceLink CDSDsmFile::audioSourceLink(&classInfo, &IDSAudioSource::interfaceInfo,
    CastClassInterface<CDSDsmFile, IDSAudioSource>);

CDSInterfaceLink CDSDsmFile::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSDsmFile, IDSReferenced>);

CDSInterfaceLink CDSDsmFile::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSDsmFile, IDSStreamable>);

CDSInterfaceLink CDSDsmFile::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSDsmFile, IDSResource>);

void CDSDsmFile::Read(Handle& handle, void* buffer, uint size) {
    Cursor* cursor = reinterpret_cast<Cursor*>(handle);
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

void CDSDsmFile::DecodeFrame(CursorHandle& handle, IDSImage* image) {
    Cursor* cursor = reinterpret_cast<Cursor*>(handle);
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

CDSDsmFile::CDSDsmFile() {}

ClassRegEntry* CDSDsmFile::GetObjectClassTable() {
    return &classInfo;
}

void CDSDsmFile::ReleaseObject() {
    ReleaseRef();
}

CDSDsmFile::~CDSDsmFile() {}

void CDSDsmFile::Deserialize(IDSStream* stream) {
    stream->AddRef();
    source.Reset(stream);
    streamStart = source->TellPosition();
    source->ReadBytes(&streamSize, sizeof(streamSize));
    source->ReadBytes(&dimensions, VideoHeaderSize);
    source->ReadBytes(&this->IDSAudioSource::format, sizeof(IDSAudioSource::Format));
}

void CDSDsmFile::ReleaseHandle(Cursor* cursor, uchar user) {
    cursor->users &= ~user;
    if (!(cursor->users & (Audio | Video))) {
        int index = cursors.IndexOf(cursor);
        if (index >= 0)
            cursors.RemoveRange(index, 1);
        delete cursor;
    }
}

void* CDSDsmFile::CreateObject() {
    return new CDSDsmFile;
}

void CDSDsmFile::Close(Handle handle) {
    ReleaseHandle(reinterpret_cast<Cursor*>(handle), Audio);
}

void CDSDsmFile::ReleaseCursor(CursorHandle cursor) {
    ReleaseHandle(reinterpret_cast<Cursor*>(cursor), Video);
}

CDSDsmFile::Cursor* CDSDsmFile::AcquireHandle(uchar user) {
    if (cursors.size > 0) {
        Cursor* last = cursors.Get<Cursor>(cursors.size - 1);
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

IDSAudioSource::Handle CDSDsmFile::Open() {
    Cursor* cursor = AcquireHandle(Audio);
    cursor->audioRemaining = 0;
    return reinterpret_cast<Handle>(cursor);
}

IDSVideoSource::CursorHandle CDSDsmFile::CreateCursor() {
    return reinterpret_cast<CursorHandle>(AcquireHandle(Video));
}

IDSImage* CDSDsmFile::CreateBoundClone() {
    return new CDSImage(dimensions, IDSVideoSource::format, true);
}
