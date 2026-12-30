#include "CDSDsmFile.h"
#include "CDSQueueStream.h"
#include "CDSJpegImage.h"
#include "CDSException.h"

DS_IMPLEMENT_CLASS(CDSDsmFile, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSDsmFile, IDSVideoSource, videoSourceLink);
DS_IMPLEMENT_INTERFACE(CDSDsmFile, IDSAudioSource, audioSourceLink);
DS_IMPLEMENT_INTERFACE(CDSDsmFile, IDSReferenced, referencedLink);
DS_IMPLEMENT_INTERFACE(CDSDsmFile, IDSStreamable, streamableLink);
DS_IMPLEMENT_INTERFACE(CDSDsmFile, IDSResource, resourceLink);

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
            int jpegBytes;
            source->ReadValue(jpegBytes);
            cursor->offset += sizeof(jpegBytes) + jpegBytes;
            cursor->videoFrames.Lock();
            try {
                cursor->videoFrames.WriteValue(jpegBytes);
                cursor->videoFrames.AppendStream(source, jpegBytes);
                cursor->videoFrames.Unlock();
            } catch (CDSException*) {
                cursor->videoFrames.Unlock();
                throw;
            }
            ++cursor->pendingFrames;
            source->ReadValue(cursor->audioRemaining);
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
        int jpegBytes;
        cursor->videoFrames.ReadValue(jpegBytes);
        CDSQueueStream frame(&cursor->videoFrames, jpegBytes, 0);
        CDSJpegImage::DecompressToImage(&frame, jpegBytes, image);
        frame.Close();
        cursor->videoFrames.Skip(jpegBytes);
        cursor->videoFrames.Unlock();
    } catch (CDSException*) {
        cursor->videoFrames.Unlock();
        throw;
    }
    image->NotifyDirtyAll();
}

CDSDsmFile::CDSDsmFile() {}

void CDSDsmFile::ReleaseObject() {
    ReleaseRef();
}

CDSDsmFile::~CDSDsmFile() {}

void CDSDsmFile::Deserialize(IDSStream* stream) {
    stream->AddRef();
    source.Reset(stream);
    streamStart = source->TellPosition();
    source->ReadValue(streamSize);
    source->ReadValue(IDSVideoSource::format);
    source->ReadValue(IDSAudioSource::format);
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

IDSImage* CDSDsmFile::CreateFrameImage() {
    return new CDSImage(IDSVideoSource::format.dimensions, IDSVideoSource::format.pixelFormat, true);
}
