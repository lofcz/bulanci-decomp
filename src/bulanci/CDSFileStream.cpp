#include "CDSFileStream.h"

// !PROLOGUE BEGIN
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
// !PROLOGUE END

// !FUNC 0x0047cf50 BEGIN
ClassRegEntry fileStreamClass(CDSFileStream::ClassId, &objectClass, CDSFileStream::CreateObject);
// !FUNC 0x0047cf50 END

// !FUNC 0x0047e930 BEGIN
// !FUNC 0x0047e930 END

// !FUNC 0x0047cf80 BEGIN
CDSInterfaceLink fileStreamReferenced(&fileStreamClass, &referencedInterface,
    CastClassInterface<CDSFileStream, IDSReferenced>);
// !FUNC 0x0047cf80 END

// !FUNC 0x0047e940 BEGIN
// !FUNC 0x0047e940 END

// !FUNC 0x0047cfb0 BEGIN
CDSInterfaceLink fileStreamStream(&fileStreamClass, &streamInterface,
    CastClassInterface<CDSFileStream, IDSStream>);
// !FUNC 0x0047cfb0 END

// !FUNC 0x0047e950 BEGIN
// !FUNC 0x0047e950 END

// !FUNC 0x0043bdd0 BEGIN
// !FUNC 0x0043bdd0 END

// !FUNC 0x0047cfe0 BEGIN
CDSInterfaceLink fileStreamClonable(&fileStreamClass, &clonableInterface,
    CastClassInterface<CDSFileStream, IDSClonable>);
// !FUNC 0x0047cfe0 END

// !FUNC 0x0047e960 BEGIN
// !FUNC 0x0047e960 END

// !FUNC 0x004291c0 BEGIN
// !FUNC 0x004291c0 END

// !FUNC 0x00401540 BEGIN
CDSFileStream::CDSFileStream(CDsString path, uint mode) : handle(INVALID_HANDLE_VALUE) {
    Open(path, mode);
}
// !FUNC 0x00401540 END

// !FUNC 0x00401600 BEGIN
CDSClassRegistry* IDSReferenced::GetInterfaceTypeInfo() {
    return &referencedInterface;
}
// !FUNC 0x00401600 END

// !FUNC 0x00401610 BEGIN
CDSClassRegistry* IDSClonable::GetInterfaceTypeInfo() {
    return &clonableInterface;
}
// !FUNC 0x00401610 END

// !FUNC 0x00401620 BEGIN
CDSClassRegistry* IDSStream::GetInterfaceTypeInfo() {
    return &streamInterface;
}
// !FUNC 0x00401620 END

// !FUNC 0x00401630 BEGIN
ClassRegEntry* CDSFileStream::GetObjectClassTable() {
    return &fileStreamClass;
}
// !FUNC 0x00401630 END

// !FUNC 0x00401640 BEGIN
void CDSFileStream::Close() {
    CloseFileHandle();
    flags = Closed;
}
// !FUNC 0x00401640 END

// !FUNC 0x00401660 BEGIN
void CDSFileStream::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00401660 END

// !FUNC 0x00401690 BEGIN
// !FUNC 0x00401690 END

// !FUNC 0x004016a0 BEGIN
// !FUNC 0x004016a0 END

// !FUNC 0x004016b0 BEGIN
// !FUNC 0x004016b0 END

// !FUNC 0x004016c0 BEGIN
CDSFileStream::~CDSFileStream() {
    CloseFileHandle();
}
// !FUNC 0x004016c0 END

// !FUNC 0x00401740 BEGIN
CDsString CDSFileStream::GetStreamName() {
    return name;
}
// !FUNC 0x00401740 END

// !FUNC 0x00401770 BEGIN
// !FUNC 0x00401770 END

// !FUNC 0x00409260 BEGIN
// !FUNC 0x00409260 END

// !FUNC 0x00409450 BEGIN
// !FUNC 0x00409450 END

// !FUNC 0x00409490 BEGIN
// !FUNC 0x00409490 END

// !FUNC 0x00409970 BEGIN
// !FUNC 0x00409970 END

// !FUNC 0x00429300 BEGIN
// !FUNC 0x00429300 END

// !FUNC 0x004333e0 BEGIN
void CDSFileStream::CloseFileHandle() {
    if (handle != INVALID_HANDLE_VALUE) {
        CloseHandle(handle);
        handle = INVALID_HANDLE_VALUE;
    }
}
// !FUNC 0x004333e0 END

// !FUNC 0x00433400 BEGIN
void CDSFileStream::ReadBytes(void* buffer, uint size) {
    if (size) {
        DWORD bytesRead = 0;
        if (!ReadFile(handle, buffer, size, &bytesRead, NULL))
            _Globals::RaiseStreamException(ReadError, this);
        if (size != bytesRead)
            _Globals::ThrowStreamErrorNoReturn(ReadError, this, ERROR_HANDLE_EOF);
    }
}
// !FUNC 0x00433400 END

// !FUNC 0x00433470 BEGIN
void CDSFileStream::WriteBytes(const void* buffer, uint size) {
    if (size) {
        DWORD bytesWritten = 0;
        if (!WriteFile(handle, buffer, size, &bytesWritten, NULL) || bytesWritten != size)
            _Globals::RaiseStreamException(WriteError, this);
    }
}
// !FUNC 0x00433470 END

// !FUNC 0x004334c0 BEGIN
void CDSFileStream::LockRegion(longlong offset, longlong size) {
    if (!LockFile(handle, LowPart(offset), HighPart(offset), LowPart(size), HighPart(size)))
        _Globals::RaiseStreamException(LockError, this);
}
// !FUNC 0x004334c0 END

// !FUNC 0x00433510 BEGIN
void CDSFileStream::UnlockRegion(longlong offset, longlong size) {
    if (!UnlockFile(handle, LowPart(offset), HighPart(offset), LowPart(size), HighPart(size)))
        _Globals::RaiseStreamException(UnlockError, this);
}
// !FUNC 0x00433510 END

// !FUNC 0x00433560 BEGIN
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
// !FUNC 0x00433560 END

// !FUNC 0x004335e0 BEGIN
void CDSFileStream::SetSize(longlong size) {
    longlong savedPosition = TellPosition();
    if (size != UseCurrentPosition)
        Seek(size, SeekFromStart);
    if (!SetEndOfFile(handle))
        _Globals::RaiseStreamException(SizeError, this);
    if (size != UseCurrentPosition)
        Seek(savedPosition, SeekFromStart);
}
// !FUNC 0x004335e0 END

// !FUNC 0x00433660 BEGIN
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
// !FUNC 0x00433660 END

// !FUNC 0x004336c0 BEGIN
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
// !FUNC 0x004336c0 END

// !FUNC 0x00433720 BEGIN
void CDSFileStream::Flush() {
    if (!FlushFileBuffers(handle))
        _Globals::RaiseStreamException(FlushError, this);
}
// !FUNC 0x00433720 END

// !FUNC 0x00433750 BEGIN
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
// !FUNC 0x00433750 END

// !FUNC 0x00433880 BEGIN
void* CDSFileStream::CreateObject() {
    return new CDSFileStream;
}
// !FUNC 0x00433880 END

// !FUNC 0x004338d0 BEGIN
CDSObject* CDSFileStream::Clone() {
    return new CDSFileStream(name, flags);
}
// !FUNC 0x004338d0 END
