#include "CDSFileStream.h"
#include "CDSStreamException.h"
#include "CDSClassRegistry.h"

static inline DWORD LowPart(longlong value) {
    return static_cast<DWORD>(value);
}

static inline DWORD HighPart(longlong value) {
    return static_cast<DWORD>(value >> 32);
}

CDSObject* CDSFileStream::GetOwner() {
    return this;
}

ClassRegEntry CDSFileStream::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink fileStreamReferenced(&CDSFileStream::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSFileStream, IDSReferenced>);

CDSInterfaceLink fileStreamStream(&CDSFileStream::classInfo, &IDSStream::interfaceInfo,
    CastClassInterface<CDSFileStream, IDSStream>);

CDSInterfaceLink fileStreamClonable(&CDSFileStream::classInfo, &IDSClonable::interfaceInfo,
    CastClassInterface<CDSFileStream, IDSClonable>);

CDSFileStream::CDSFileStream(CDsString path, uint mode) : handle(INVALID_HANDLE_VALUE) {
    Open(path, mode);
}

CDSClassRegistry* IDSReferenced::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

CDSClassRegistry* IDSClonable::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

CDSClassRegistry* IDSStream::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

ClassRegEntry* CDSFileStream::GetObjectClassTable() {
    return &classInfo;
}

void CDSFileStream::Close() {
    CloseFileHandle();
    flags = Closed;
}

void CDSFileStream::ReleaseObject() {
    ReleaseRef();
}

CDSFileStream::~CDSFileStream() {
    CloseFileHandle();
}

CDsString CDSFileStream::GetStreamName() {
    return name;
}

void CDSFileStream::CloseFileHandle() {
    if (handle != INVALID_HANDLE_VALUE) {
        CloseHandle(handle);
        handle = INVALID_HANDLE_VALUE;
    }
}

void CDSFileStream::ReadBytes(void* buffer, uint size) {
    if (size) {
        DWORD bytesRead = 0;
        if (!ReadFile(handle, buffer, size, &bytesRead, NULL))
            CDSStreamException::ThrowLastError(ReadError, this);
        if (size != bytesRead)
            CDSStreamException::Throw(ReadError, this, ERROR_HANDLE_EOF);
    }
}

void CDSFileStream::WriteBytes(const void* buffer, uint size) {
    if (size) {
        DWORD bytesWritten = 0;
        if (!WriteFile(handle, buffer, size, &bytesWritten, NULL) || bytesWritten != size)
            CDSStreamException::ThrowLastError(WriteError, this);
    }
}

void CDSFileStream::LockRegion(longlong offset, longlong size) {
    if (!LockFile(handle, LowPart(offset), HighPart(offset), LowPart(size), HighPart(size)))
        CDSStreamException::ThrowLastError(LockError, this);
}

void CDSFileStream::UnlockRegion(longlong offset, longlong size) {
    if (!UnlockFile(handle, LowPart(offset), HighPart(offset), LowPart(size), HighPart(size)))
        CDSStreamException::ThrowLastError(UnlockError, this);
}

void CDSFileStream::Seek(longlong offset, int origin) {
    DWORD method;
    switch (origin) {
    case SeekFromStart:   method = FILE_BEGIN;   break;
    case SeekFromCurrent: method = FILE_CURRENT; break;
    case SeekFromEnd:     method = FILE_END;     break;
    }
    long high = HighPart(offset);
    if (SetFilePointer(handle, LowPart(offset), &high, method) == INVALID_SET_FILE_POINTER) {
        DWORD error = GetLastError();
        if (error)
            CDSStreamException::Throw(SeekError, this, error);
    }
}

void CDSFileStream::SetSize(longlong size) {
    longlong savedPosition = TellPosition();
    if (size != UseCurrentPosition)
        Seek(size, SeekFromStart);
    if (!SetEndOfFile(handle))
        CDSStreamException::ThrowLastError(SizeError, this);
    if (size != UseCurrentPosition)
        Seek(savedPosition, SeekFromStart);
}

longlong CDSFileStream::GetSize() {
    DWORD high;
    DWORD low = GetFileSize(handle, &high);
    if (low == INVALID_FILE_SIZE) {
        DWORD error = GetLastError();
        if (error)
            CDSStreamException::Throw(SizeError, this, error);
    }
    return (static_cast<longlong>(high) << 32) + low;
}

longlong CDSFileStream::TellPosition() {
    long high = 0;
    DWORD low = SetFilePointer(handle, 0, &high, FILE_CURRENT);
    if (low == INVALID_SET_FILE_POINTER) {
        DWORD error = GetLastError();
        if (error)
            CDSStreamException::Throw(SeekError, this, error);
    }
    return (static_cast<longlong>(high) << 32) + low;
}

void CDSFileStream::Flush() {
    if (!FlushFileBuffers(handle))
        CDSStreamException::ThrowLastError(FlushError, this);
}

void CDSFileStream::Open(CDsString path, uint mode) {
    DWORD access = 0;
    if (mode & Read)
        access |= GENERIC_READ;
    if (mode & Write)
        access |= GENERIC_WRITE;

    DWORD disposition;
    uint creationMode = mode & (Write | Truncate);
    if (creationMode == (Write | Truncate))
        disposition = CREATE_ALWAYS;
    else if (creationMode == Write)
        disposition = OPEN_ALWAYS;
    else
        disposition = OPEN_EXISTING;

    DWORD attributes = 0;
    if (mode & Temporary)
        attributes = FILE_ATTRIBUTE_TEMPORARY | FILE_FLAG_DELETE_ON_CLOSE;

    DWORD share = 0;
    if (mode & Share) {
        if (mode & Read)
            share |= FILE_SHARE_READ;
        if (mode & Write)
            share |= FILE_SHARE_WRITE;
    }

    name = path;
    HANDLE file = CreateFileW(path.c_str(), access, share, NULL, disposition, attributes, NULL);
    if (file == INVALID_HANDLE_VALUE)
        CDSStreamException::ThrowLastError(OpenError, this);
    handle = file;
    flags = mode;
}

void* CDSFileStream::CreateObject() {
    return new CDSFileStream;
}

CDSObject* CDSFileStream::Clone() {
    return new CDSFileStream(name, flags);
}
