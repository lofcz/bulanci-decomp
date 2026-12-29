#include "CDSFileStream.h"

// !PROLOGUE BEGIN
typedef long* PLONG;
typedef DWORD* LPDWORD;
#include "_Globals.h"
#include "CDSClassRegistry.h"

extern "C" {
    __declspec(dllimport) BOOL __stdcall CloseHandle(HANDLE);
    __declspec(dllimport) HANDLE __stdcall CreateFileW(const wchar_t*, DWORD, DWORD, void*, DWORD, DWORD, HANDLE);
    __declspec(dllimport) BOOL __stdcall ReadFile(HANDLE, LPVOID, DWORD, LPDWORD, void*);
    __declspec(dllimport) BOOL __stdcall WriteFile(HANDLE, const void*, DWORD, LPDWORD, void*);
    __declspec(dllimport) BOOL __stdcall LockFile(HANDLE, DWORD, DWORD, DWORD, DWORD);
    __declspec(dllimport) BOOL __stdcall UnlockFile(HANDLE, DWORD, DWORD, DWORD, DWORD);
    __declspec(dllimport) DWORD __stdcall SetFilePointer(HANDLE, long, PLONG, DWORD);
    __declspec(dllimport) DWORD __stdcall GetLastError();
    __declspec(dllimport) BOOL __stdcall SetEndOfFile(HANDLE);
    __declspec(dllimport) DWORD __stdcall GetFileSize(HANDLE, LPDWORD);
    __declspec(dllimport) BOOL __stdcall FlushFileBuffers(HANDLE);
}

CDSObject* CDSFileStream::GetOwner() {
    return reinterpret_cast<CDSObject*>(this);
}
// !PROLOGUE END

// !FUNC 0x0047cf50 BEGIN
/* 47CF50-47CF72 00022 */
ClassRegEntry fileStreamClass(0x3, reinterpret_cast<ClassRegEntry*>(&DAT_004b7bfc), CDSFileStream::CreateObject);
// !FUNC 0x0047cf50 END

// !FUNC 0x0047e930 BEGIN
/* 47E930-47E931 00001 */
// Compiler-generated exit callback for fileStreamClass.
// !FUNC 0x0047e930 END

// !FUNC 0x0047cf80 BEGIN
/* 47CF80-47CFA5 00025 */
CDSInterfaceLink fileStreamReferenced(&fileStreamClass, reinterpret_cast<CDSClassRegistry*>(&DAT_004b7c20),
    CastClassInterface<CDSFileStream, IDSReferenced>);
// !FUNC 0x0047cf80 END

// !FUNC 0x0047e940 BEGIN
/* 47E940-47E941 00001 */
// Compiler-generated exit callback for fileStreamReferenced.
// !FUNC 0x0047e940 END

// !FUNC 0x0047cfb0 BEGIN
/* 47CFB0-47CFD5 00025 */
CDSInterfaceLink fileStreamStream(&fileStreamClass, reinterpret_cast<CDSClassRegistry*>(&DAT_004b7ce0),
    CastClassInterface<CDSFileStream, IDSStream>);
// !FUNC 0x0047cfb0 END

// !FUNC 0x0047e950 BEGIN
/* 47E950-47E951 00001 */
// Compiler-generated exit callback for fileStreamStream.
// !FUNC 0x0047e950 END

// !FUNC 0x0043bdd0 BEGIN
/* 43BDD0-43BDDF 0000F */
// CastClassInterface specialization for IDSStream.
// !FUNC 0x0043bdd0 END

// !FUNC 0x0047cfe0 BEGIN
/* 47CFE0-47D005 00025 */
CDSInterfaceLink fileStreamClonable(&fileStreamClass, reinterpret_cast<CDSClassRegistry*>(&DAT_004b7c28),
    CastClassInterface<CDSFileStream, IDSClonable>);
// !FUNC 0x0047cfe0 END

// !FUNC 0x0047e960 BEGIN
/* 47E960-47E961 00001 */
// Compiler-generated exit callback for fileStreamClonable.
// !FUNC 0x0047e960 END

// !FUNC 0x004291c0 BEGIN
/* 4291C0-4291CF 0000F */
// CastClassInterface specialization for IDSClonable.
// !FUNC 0x004291c0 END

// !FUNC 0x00401540 BEGIN
/* 401540-4015FC 000BC */
CDSFileStream::CDSFileStream(CDsString path, uint mode) : handle(reinterpret_cast<HANDLE>(-1)) {
    Open(path, mode);
}
// !FUNC 0x00401540 END

// !FUNC 0x00401600 BEGIN
/* 401600-401606 00006 */
uchar* IDSReferenced::GetInterfaceTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7c20);
}
// !FUNC 0x00401600 END

// !FUNC 0x00401610 BEGIN
/* 401610-401616 00006 */
uchar* IDSClonable::GetInterfaceTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7c28);
}
// !FUNC 0x00401610 END

// !FUNC 0x00401620 BEGIN
/* 401620-401626 00006 */
uchar* IDSStream::GetInterfaceTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7ce0);
}
// !FUNC 0x00401620 END

// !FUNC 0x00401630 BEGIN
/* 401630-401636 00006 */
char** CDSFileStream::GetObjectClassTable() {
    return reinterpret_cast<char**>(&fileStreamClass);
}
// !FUNC 0x00401630 END

// !FUNC 0x00401640 BEGIN
/* 401640-401654 00014 */
void CDSFileStream::Close() {
    CloseFileHandle();
    flags = Closed;
}
// !FUNC 0x00401640 END

// !FUNC 0x00401660 BEGIN
/* 401660-401689 00029 */
void CDSFileStream::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00401660 END

// !FUNC 0x00401690 BEGIN
/* 401690-401698 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00401690 END

// !FUNC 0x004016a0 BEGIN
/* 4016A0-4016A8 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x004016a0 END

// !FUNC 0x004016b0 BEGIN
/* 4016B0-4016B8 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x004016b0 END

// !FUNC 0x004016c0 BEGIN
/* 4016C0-40173B 0007B */
CDSFileStream::~CDSFileStream() {
    CloseFileHandle();
}
// !FUNC 0x004016c0 END

// !FUNC 0x00401740 BEGIN
/* 401740-401766 00026 */
CDsString CDSFileStream::GetStreamName() {
    return name;
}
// !FUNC 0x00401740 END

// !FUNC 0x00401770 BEGIN
/* 401770-40178E 0001E */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00401770 END

// !FUNC 0x00409260 BEGIN
/* 409260-409268 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00409260 END

// !FUNC 0x00409450 BEGIN
/* 409450-409458 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00409450 END

// !FUNC 0x00409490 BEGIN
/* 409490-409498 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00409490 END

// !FUNC 0x00409970 BEGIN
/* 409970-409978 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00409970 END

// !FUNC 0x00429300 BEGIN
/* 429300-429308 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00429300 END

// !FUNC 0x004333e0 BEGIN
/* 4333E0-4333FB 0001B */
void CDSFileStream::CloseFileHandle() {
    if (handle != reinterpret_cast<HANDLE>(-1)) {
        CloseHandle(handle);
        handle = reinterpret_cast<HANDLE>(-1);
    }
}
// !FUNC 0x004333e0 END

// !FUNC 0x00433400 BEGIN
/* 433400-433464 00064 */
void CDSFileStream::ReadBytes(void* buffer, uint size) {
    if (size) {
        DWORD read = 0;
        if (!ReadFile(handle, buffer, size, &read, 0))
            _Globals::RaiseStreamException(1, this);
        if (size != read)
            _Globals::ThrowStreamErrorNoReturn(1, static_cast<IDSStream*>(this), 38);
    }
}
// !FUNC 0x00433400 END

// !FUNC 0x00433470 BEGIN
/* 433470-4334BE 0004E */
void CDSFileStream::WriteBytes(const void* buffer, uint size) {
    if (size) {
        DWORD written = 0;
        if (!WriteFile(handle, buffer, size, &written, NULL) || written != size)
            _Globals::RaiseStreamException(2, this);
    }
}
// !FUNC 0x00433470 END

// !FUNC 0x004334c0 BEGIN
/* 4334C0-433507 00047 */
void CDSFileStream::LockRegion(longlong offset, longlong size) {
    if (!LockFile(handle, static_cast<DWORD>(offset), static_cast<DWORD>(offset >> 32),
                  static_cast<DWORD>(size), static_cast<DWORD>(size >> 32)))
        _Globals::RaiseStreamException(5, this);
}
// !FUNC 0x004334c0 END

// !FUNC 0x00433510 BEGIN
/* 433510-433557 00047 */
void CDSFileStream::UnlockRegion(longlong offset, longlong size) {
    if (!UnlockFile(handle, static_cast<DWORD>(offset), static_cast<DWORD>(offset >> 32),
                    static_cast<DWORD>(size), static_cast<DWORD>(size >> 32)))
        _Globals::RaiseStreamException(6, this);
}
// !FUNC 0x00433510 END

// !FUNC 0x00433560 BEGIN
/* 433560-4335D6 00076 */
void CDSFileStream::Seek(longlong offset, int origin) {
    DWORD method;
    switch (origin) {
        case 0: method = 0; break;
        case 1: method = 1; break;
        case 2: method = 2; break;
    }
    long high = static_cast<long>(offset >> 32);
    if (SetFilePointer(handle, static_cast<long>(offset), &high, method) == 0xffffffffu) {
        DWORD error = GetLastError();
        if (error)
            _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), error);
    }
}
// !FUNC 0x00433560 END

// !FUNC 0x004335e0 BEGIN
/* 4335E0-433658 00078 */
void CDSFileStream::SetSize(longlong size) {
    longlong saved = TellPosition();
    if (size != -1)
        Seek(size, 0);
    if (!SetEndOfFile(handle))
        _Globals::RaiseStreamException(4, this);
    if (size != -1)
        Seek(saved, 0);
}
// !FUNC 0x004335e0 END

// !FUNC 0x00433660 BEGIN
/* 433660-4336B4 00054 */
longlong CDSFileStream::GetSize() {
    DWORD high;
    DWORD low = GetFileSize(handle, &high);
    if (low == 0xffffffff) {
        DWORD error = GetLastError();
        if (error)
            _Globals::ThrowStreamErrorNoReturn(4, static_cast<IDSStream*>(this), error);
    }
    return high * 0x100000000i64 + low;
}
// !FUNC 0x00433660 END

// !FUNC 0x004336c0 BEGIN
/* 4336C0-433720 00060 */
longlong CDSFileStream::TellPosition() {
    long high = 0;
    DWORD low = SetFilePointer(handle, 0, &high, 1);
    if (low == 0xffffffff) {
        DWORD error = GetLastError();
        if (error)
            _Globals::ThrowStreamErrorNoReturn(3, static_cast<IDSStream*>(this), error);
    }
    return high * 0x100000000i64 + low;
}
// !FUNC 0x004336c0 END

// !FUNC 0x00433720 BEGIN
/* 433720-433747 00027 */
void CDSFileStream::Flush() {
    if (!FlushFileBuffers(handle))
        _Globals::RaiseStreamException(7, this);
}
// !FUNC 0x00433720 END

// !FUNC 0x00433750 BEGIN
/* 433750-433877 00127 */
void CDSFileStream::Open(CDsString path, uint mode) {
    enum { Read = 1, Write = 2, Temporary = 4, Truncate = 8, Share = 16 };
    enum { CreateAlways = 2, OpenExisting = 3, OpenAlways = 4 };
    DWORD access = 0;
    if (mode & Read)
        access |= 0x80000000;
    if (mode & Write)
        access |= 0x40000000;

    DWORD disposition;
    if ((mode & (Write | Truncate)) == (Write | Truncate))
        disposition = CreateAlways;
    else if ((mode & (Write | Truncate)) == Write)
        disposition = OpenAlways;
    else
        disposition = OpenExisting;

    DWORD attributes = 0;
    if (mode & Temporary)
        attributes = 0x04000100; // Temporary file deleted on close.
    DWORD share = 0;
    if (mode & Share) {
        if (mode & Read)
            share |= 1;
        if (mode & Write)
            share |= 2;
    }

    name = path;
    HANDLE file = CreateFileW(path.c_str(), access, share, 0, disposition, attributes, 0);
    if (file == reinterpret_cast<HANDLE>(-1))
        _Globals::RaiseStreamException(0, this);
    handle = file;
    flags = mode;
}
// !FUNC 0x00433750 END

// !FUNC 0x00433880 BEGIN
/* 433880-4338C9 00049 */
void* CDSFileStream::CreateObject() {
    return new CDSFileStream;
}
// !FUNC 0x00433880 END

// !FUNC 0x004338d0 BEGIN
/* 4338D0-433940 00070 */
CDSObject* CDSFileStream::Clone() {
    return reinterpret_cast<CDSObject*>(new CDSFileStream(name, flags));
}
// !FUNC 0x004338d0 END

