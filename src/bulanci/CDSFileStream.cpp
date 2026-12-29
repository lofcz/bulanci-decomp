#include "CDSFileStream.h"
#include "_Globals.h"
#include "CDSClassRegistry.h"

extern "C" {
    __declspec(dllimport) BOOL __stdcall CloseHandle(HANDLE);
    __declspec(dllimport) HANDLE __stdcall CreateFileW(const wchar_t* path, DWORD access, DWORD share,
        void* security, DWORD disposition, DWORD attributes, HANDLE templateFile);
    __declspec(dllimport) BOOL __stdcall ReadFile(HANDLE, LPVOID, DWORD, DWORD*, void*);
    __declspec(dllimport) BOOL __stdcall WriteFile(HANDLE, const void*, DWORD, DWORD*, void*);
    __declspec(dllimport) BOOL __stdcall LockFile(HANDLE, DWORD, DWORD, DWORD, DWORD);
    __declspec(dllimport) BOOL __stdcall UnlockFile(HANDLE, DWORD, DWORD, DWORD, DWORD);
    __declspec(dllimport) DWORD __stdcall SetFilePointer(HANDLE, long, long*, DWORD);
    __declspec(dllimport) DWORD __stdcall GetLastError();
    __declspec(dllimport) BOOL __stdcall SetEndOfFile(HANDLE);
    __declspec(dllimport) DWORD __stdcall GetFileSize(HANDLE, DWORD*);
    __declspec(dllimport) BOOL __stdcall FlushFileBuffers(HANDLE);
}

static inline DWORD LowPart(longlong value) {
    return static_cast<DWORD>(value);
}

static inline DWORD HighPart(longlong value) {
    return static_cast<DWORD>(value >> 32);
}

CDSObject* CDSFileStream::GetOwner() {
    return this;
}

ClassRegEntry fileStreamClass(CDSFileStream::ClassId, &objectClass, CDSFileStream::CreateObject);

CDSInterfaceLink fileStreamReferenced(&fileStreamClass, &referencedInterface,
    CastClassInterface<CDSFileStream, IDSReferenced>);

CDSInterfaceLink fileStreamStream(&fileStreamClass, &streamInterface,
    CastClassInterface<CDSFileStream, IDSStream>);

CDSInterfaceLink fileStreamClonable(&fileStreamClass, &clonableInterface,
    CastClassInterface<CDSFileStream, IDSClonable>);

CDSFileStream::CDSFileStream(CDsString path, uint mode) : handle(INVALID_HANDLE_VALUE) {
    Open(path, mode);
}

CDSClassRegistry* IDSReferenced::GetInterfaceTypeInfo() {
    return &referencedInterface;
}

CDSClassRegistry* IDSClonable::GetInterfaceTypeInfo() {
    return &clonableInterface;
}

CDSClassRegistry* IDSStream::GetInterfaceTypeInfo() {
    return &streamInterface;
}

ClassRegEntry* CDSFileStream::GetObjectClassTable() {
    return &fileStreamClass;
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
            _Globals::RaiseStreamException(ReadError, this);
        if (size != bytesRead)
            _Globals::ThrowStreamErrorNoReturn(ReadError, this, ERROR_HANDLE_EOF);
    }
}

void CDSFileStream::WriteBytes(const void* buffer, uint size) {
    if (size) {
        DWORD bytesWritten = 0;
        if (!WriteFile(handle, buffer, size, &bytesWritten, NULL) || bytesWritten != size)
            _Globals::RaiseStreamException(WriteError, this);
    }
}

void CDSFileStream::LockRegion(longlong offset, longlong size) {
    if (!LockFile(handle, LowPart(offset), HighPart(offset), LowPart(size), HighPart(size)))
        _Globals::RaiseStreamException(LockError, this);
}

void CDSFileStream::UnlockRegion(longlong offset, longlong size) {
    if (!UnlockFile(handle, LowPart(offset), HighPart(offset), LowPart(size), HighPart(size)))
        _Globals::RaiseStreamException(UnlockError, this);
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
            _Globals::ThrowStreamErrorNoReturn(SeekError, this, error);
    }
}

void CDSFileStream::SetSize(longlong size) {
    longlong savedPosition = TellPosition();
    if (size != UseCurrentPosition)
        Seek(size, SeekFromStart);
    if (!SetEndOfFile(handle))
        _Globals::RaiseStreamException(SizeError, this);
    if (size != UseCurrentPosition)
        Seek(savedPosition, SeekFromStart);
}

longlong CDSFileStream::GetSize() {
    DWORD high;
    DWORD low = GetFileSize(handle, &high);
    if (low == INVALID_FILE_SIZE) {
        DWORD error = GetLastError();
        if (error)
            _Globals::ThrowStreamErrorNoReturn(SizeError, this, error);
    }
    return (static_cast<longlong>(high) << 32) + low;
}

longlong CDSFileStream::TellPosition() {
    long high = 0;
    DWORD low = SetFilePointer(handle, 0, &high, FILE_CURRENT);
    if (low == INVALID_SET_FILE_POINTER) {
        DWORD error = GetLastError();
        if (error)
            _Globals::ThrowStreamErrorNoReturn(SeekError, this, error);
    }
    return (static_cast<longlong>(high) << 32) + low;
}

void CDSFileStream::Flush() {
    if (!FlushFileBuffers(handle))
        _Globals::RaiseStreamException(FlushError, this);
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
        _Globals::RaiseStreamException(OpenError, this);
    handle = file;
    flags = mode;
}

void* CDSFileStream::CreateObject() {
    return new CDSFileStream;
}

CDSObject* CDSFileStream::Clone() {
    return new CDSFileStream(name, flags);
}
