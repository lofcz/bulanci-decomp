#include "CDsString.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "ATL.h"
#include "Runtime.h"
#include "IDSStream.h"
#include "CDSFileStream.h"
#include "CDSApiException.h"
#include <string.h>
extern "C" int __cdecl _wtoi(const wchar_t* text);

extern "C" {
    __declspec(dllimport) int __stdcall lstrlenW(const wchar_t* text);
    __declspec(dllimport) int __stdcall WideCharToMultiByte(uint codePage, DWORD flags,
        const wchar_t* text, int length, char* output, int capacity, const char* replacement, BOOL* usedReplacement);
    __declspec(dllimport) DWORD __stdcall GetFileAttributesW(const wchar_t* path);
    __declspec(dllimport) DWORD __stdcall GetTempPathW(DWORD length, wchar_t* buffer);
    __declspec(dllimport) DWORD __stdcall FormatMessageW(DWORD flags, const void* source,
        DWORD messageId, DWORD language, wchar_t* buffer, DWORD size, va_list* args);
    __declspec(dllimport) void* __stdcall LocalFree(void* memory);
    __declspec(dllimport) int __stdcall lstrlenA(const char* text);
    __declspec(dllimport) int __stdcall MultiByteToWideChar(uint codePage, DWORD flags,
        const char* text, int length, wchar_t* output, int capacity);
    __declspec(dllimport) DWORD __stdcall GetLastError();
}

inline CDsString::CDsString(int capacity, int length)
    : data(Allocate(capacity, length)) {}

inline CDsString::CDsString(const wchar_t* text, int capacity, int length)
    : data(Copy(text, capacity, length)) {}

inline CDsString::StringBytes::StringBytes(uint length) {
    data = static_cast<char*>(DAT_004b7c94.Allocate(length));
}

inline CDsString::StringBytes::~StringBytes() {
    if (data)
        DAT_004b7c94.Free(data);
}

// !PROLOGUE END

// !FUNC 0x0042d2d0 BEGIN
void CDsString::Header::Release() {
    if (--references == 0)
        DAT_004b7c94.Free(this);
}
// !FUNC 0x0042d2d0 END

// !FUNC 0x0042d350 BEGIN
wchar_t* CDsString::Header::Allocate(int capacity, int length) {
    if (!capacity)
        return 0;
    Header* block = static_cast<Header*>(DAT_004b7c94.Allocate(
        sizeof(Header) + (capacity + 1) * sizeof(wchar_t)));
    block->capacity = capacity;
    block->references = 1;
    block->length = length;
    wchar_t* text = reinterpret_cast<wchar_t*>(block + 1);
    text[length] = 0;
    return text;
}
// !FUNC 0x0042d350 END

// !FUNC 0x0042d390 BEGIN
wchar_t* CDsString::Allocate(int capacity, int length) {
    return Header::Allocate(capacity, length);
}
// !FUNC 0x0042d390 END

// !FUNC 0x0042d3a0 BEGIN
wchar_t* CDsString::Copy(const wchar_t* source, int capacity, int length) {
    wchar_t* text = Header::Allocate(capacity, capacity);
    if (source && length)
        memcpy(text, source, length * sizeof(wchar_t));
    return text;
}
// !FUNC 0x0042d3a0 END

// !FUNC 0x0042d3e0 BEGIN
void CDsString::Header::SetLength(int count) {
    length = count;
    reinterpret_cast<wchar_t*>(this + 1)[count] = 0;
}
// !FUNC 0x0042d3e0 END

// !FUNC 0x0042d710 BEGIN
CDsString& CDsString::FormatV(const wchar_t* format, va_list& args) {
    wchar_t text[0x4000];
    Runtime::MSVCRT::_vswprintf(text, const_cast<wchar_t*>(format), reinterpret_cast<int>(args));
    Assign(text);
    return *this;
}
// !FUNC 0x0042d710 END

// !FUNC 0x0042d8a0 BEGIN
CDsString& CDsString::Assign(long value) {
    return Format(L"%ld", value);
}
// !FUNC 0x0042d8a0 END

// !FUNC 0x0042d770 BEGIN
CDsString& CDsString::Format(const wchar_t* format, ...) {
    va_list args;
    va_start(args, format);
    FormatV(format, args);
    va_end(args);
    return *this;
}
// !FUNC 0x0042d770 END

// !FUNC 0x00434bd0 BEGIN
CDsString CDsString::FromWin32Error(DWORD error) {
    const DWORD allocateBuffer = 0x100;
    const DWORD ignoreInserts = 0x200;
    const DWORD fromSystem = 0x1000;
    const DWORD defaultLanguage = 0x400;
    wchar_t* message = 0;
    FormatMessageW(allocateBuffer | ignoreInserts | fromSystem, 0, error, defaultLanguage,
                   reinterpret_cast<wchar_t*>(&message), 0, 0);
    CDsString result(message);
    LocalFree(message);
    return result;
}
// !FUNC 0x00434bd0 END

// !FUNC 0x0042d7a0 BEGIN
int CDsString::Compare(const CDsString& other) const {
    return Compare(other.data);
}
// !FUNC 0x0042d7a0 END

// !FUNC 0x0042d440 BEGIN
void CDsString::Write(IDSStream* stream) const {
    int length = Length();
    stream->WriteBytes(&length, sizeof(length));
    if (length)
        stream->WriteBytes(data, length * sizeof(wchar_t));
}
// !FUNC 0x0042d440 END

// !FUNC 0x0042e140 BEGIN
CDsString& CDsString::Read(IDSStream* stream) {
    int length;
    stream->ReadBytes(&length, sizeof(length));
    if (!length)
        return Clear();
    if (data && length <= header()->capacity && header()->references == 1) {
        stream->ReadBytes(data, length * sizeof(wchar_t));
        header()->SetLength(length);
    } else {
        CDsString replacement(length, length);
        stream->ReadBytes(replacement.data, length * sizeof(wchar_t));
        *this = replacement;
    }
    return *this;
}
// !FUNC 0x0042e140 END

// !FUNC 0x0042d850 BEGIN
void CDsString::EnsureUnique() {
    if (data && header()->references != 1) {
        wchar_t* replacement = Copy(data, header()->capacity, header()->length);
        (reinterpret_cast<Header*>(replacement) - 1)->SetLength(Length());
        header()->Release();
        data = replacement;
    }
}
// !FUNC 0x0042d850 END

// !FUNC 0x0042dc50 BEGIN
CDsString& CDsString::Clear() {
    if (data) {
        EnsureUnique();
        header()->SetLength(0);
    }
    return *this;
}
// !FUNC 0x0042dc50 END

// !FUNC 0x00401350 BEGIN
CDsString CDsString::GetPathExtension() const {
    CDsString extension;
    SplitPath(0, 0, &extension);
    return extension;
}
// !FUNC 0x00401350 END

// !FUNC 0x0042d3f0 BEGIN
int CDsString::Compare(const wchar_t* text) const {
    return wcscmp(data ? data : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0),
                  text ? text : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0));
}
// !FUNC 0x0042d3f0 END

// !FUNC 0x0042d490 BEGIN
CDsString& CDsString::operator=(const CDsString& other) {
    int length = other.Length();
    if (data && length <= header()->capacity && header()->references == 1) {
        if (length)
            memmove(data, other.data, length * sizeof(wchar_t));
        header()->SetLength(length);
    } else {
        if (other.data)
            ++other.header()->references;
        release();
        data = other.data;
    }
    return *this;
}
// !FUNC 0x0042d490 END

// !FUNC 0x0042d510 BEGIN
CDsString& CDsString::Assign(const wchar_t* text) {
    int length = static_cast<int>(wcslen(text ? text : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0)));
    if (data && length <= header()->capacity && header()->references == 1) {
        if (length)
            memcpy(data, text, length * sizeof(wchar_t));
        header()->SetLength(length);
    } else {
        wchar_t* replacement = Copy(text, length, length);
        release();
        data = replacement;
    }
    return *this;
}
// !FUNC 0x0042d510 END

// !FUNC 0x0042d7b0 BEGIN
int CDsString::FindLast(wchar_t character, int start) const {
    int length = Length();
    if (start < 0)
        start = length - 1;
    for (; start >= 0; --start)
        if (data[start] == character)
            return start;
    return -1;
}
// !FUNC 0x0042d7b0 END

// !FUNC 0x0042d7f0 BEGIN
CDsString CDsString::Substring(int start, int count) const {
    int length = Length();
    if (count < 0)
        count = length - start;
    if (count > length - start)
        count = length - start;
    CDsString result;
    if (count > 0)
        result.data = Copy(data + start, count, count);
    return result;
}
// !FUNC 0x0042d7f0 END

// !FUNC 0x0042dc30 BEGIN
CDsString& CDsString::Lower() {
    if (data) {
        EnsureUnique();
        Runtime::MSVCRT::_wcslwr(data);
    }
    return *this;
}
// !FUNC 0x0042dc30 END

// !FUNC 0x0042dc70 BEGIN
void CDsString::SplitPath(CDsString* directory, CDsString* name, CDsString* extension) const {
    int slash = directory || name ? FindLast(L'\\', -1) : -1;
    int dot = name || extension ? FindLast(L'.', -1) : -1;
    if (directory) {
        if (slash >= 0)
            *directory = Substring(0, slash);
        else
            directory->Clear();
    }
    if (name) {
        if (dot >= 0)
            *name = Substring(slash + 1, dot - slash - 1);
        else if (slash >= 0)
            *name = Substring(slash + 1, -1);
        else
            *name = *this;
    }
    if (extension) {
        if (dot >= 0)
            *extension = Substring(dot + 1, -1);
        else
            extension->Clear();
    }
}
// !FUNC 0x0042dc70 END

// !FUNC 0x0042dec0 BEGIN
void CDsString::SplitDirectory(CDsString* directory, CDsString* name) const {
    int slash = FindLast(L'\\', -1);
    if (slash >= 0) {
        if (directory)
            *directory = Substring(0, slash);
        if (name)
            *name = Substring(slash + 1, -1);
    } else {
        if (directory)
            directory->Clear();
        if (name)
            *name = *this;
    }
}
// !FUNC 0x0042dec0 END

// !FUNC 0x0042dfc0 BEGIN
CDsString& CDsString::UpdatePath(const wchar_t* directory, const wchar_t* name) {
    CDsString folder;
    CDsString file;
    SplitDirectory(&folder, &file);
    if (directory)
        folder.Assign(directory);
    if (name)
        file.Assign(name);

    int length = folder.Length();
    if (length && folder.data[length - 1] != L'\\') {
        wchar_t separator[] = L"\\";
        folder.Replace(length, 0, separator, 1);
    }

    const wchar_t* empty = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0);
    return Format(L"%s%s", folder.data ? folder.data : empty, file.data ? file.data : empty);
}
// !FUNC 0x0042dfc0 END

// !FUNC 0x0042e0e0 BEGIN
CDsString CDsString::GetDirectory() const {
    CDsString directory;
    SplitDirectory(&directory, 0);
    return directory;
}
// !FUNC 0x0042e0e0 END

// !FUNC 0x0042e230 BEGIN
CDsString& CDsString::SetPath(const wchar_t* directory, const wchar_t* name) {
    CDsString folder(directory);
    CDsString file(name);
    const wchar_t* empty = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0);
    return UpdatePath(folder.data ? folder.data : empty, file.data ? file.data : empty);
}
// !FUNC 0x0042e230 END

// !FUNC 0x0042e2f0 BEGIN
CDsString& CDsString::ReadNarrow(IDSStream* stream) {
    uint length;
    stream->ReadBytes(&length, sizeof(length));
    if (!length)
        return Clear();

    StringBytes bytes(length + 1);
    stream->ReadBytes(bytes.data, length);
    bytes.data[length] = 0;
    return Assign(CDsWideConversion(bytes.data).text);
}
// !FUNC 0x0042e2f0 END

// !FUNC 0x0042e400 BEGIN
void CDsString::WriteNarrow(IDSStream* stream) const {
    uint length = Length();
    stream->WriteBytes(&length, sizeof(length));
    if (length) {
        const wchar_t* source = data ? data : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0);
        stream->WriteBytes(CDsNarrowConversion(source).text, length);
    }
}
// !FUNC 0x0042e400 END

template<int Capacity>
void CDsWideConverter<Capacity>::Convert(const char* source, uint codePage) {
    if (!source) {
        text = 0;
        return;
    }

    int length = lstrlenA(source) + 1;
    ATL::EnsureCapacity(&text, length, buffer, Capacity);
    BOOL failed = !MultiByteToWideChar(codePage, 0, source, length, text, length);
    if (failed) {
        const DWORD insufficientBuffer = 122;
        if (GetLastError() == insufficientBuffer) {
            int capacity = MultiByteToWideChar(codePage, 0, source, length, 0, 0);
            ATL::EnsureCapacity(&text, capacity, buffer, Capacity);
            failed = !MultiByteToWideChar(codePage, 0, source, length, text, capacity);
        }
        if (failed)
            ATL::ThrowWin32ErrorAsHRESULT();
    }
}

// !FUNC 0x00401290 BEGIN
template void CDsWideConverter<128>::Convert(const char*, uint);
// !FUNC 0x00401290 END

// !FUNC 0x00401d00 BEGIN
template CDsWideConverter<128>::CDsWideConverter(const char*);
// !FUNC 0x00401d00 END

// !FUNC 0x0042dab0 BEGIN
template void CDsWideConverter<0x4000>::Convert(const char*, uint);
// !FUNC 0x0042dab0 END

// !FUNC 0x0042d310 BEGIN
bool CDsString::IsDirectory(const wchar_t* path) {
    const DWORD directory = 0x10;
    DWORD attributes = GetFileAttributesW(path);
    if (attributes == 0xffffffff)
        return false;
    return (attributes & directory) != 0;
}
// !FUNC 0x0042d310 END

// !FUNC 0x0042d330 BEGIN
bool CDsString::IsFile(const wchar_t* path) {
    const DWORD directory = 0x10;
    DWORD attributes = GetFileAttributesW(path);
    if (attributes == 0xffffffff)
        return false;
    return (attributes & directory) == 0;
}
// !FUNC 0x0042d330 END

// !FUNC 0x0042d8c0 BEGIN
CDSFileStream* CDsString::OpenFile(uint mode) const {
    CDSStreamReference<CDSFileStream> file(new CDSFileStream);
    file->Open(*this, mode);
    return file.Detach();
}
// !FUNC 0x0042d8c0 END

// !FUNC 0x0042d970 BEGIN
CDsString CDsString::TempDirectory() {
    const DWORD badEnvironment = 10;
    wchar_t path[0x4000];
    path[0] = 0;
    if (!GetTempPathW(0x4000, path))
        CDSApiException::CDSApiException_ThrowFromGetLastError();

    CDsString result(path);
    if (!result.Length())
        CDSApiException::CDSApiException_ThrowFromWin32(badEnvironment);
    const wchar_t* empty = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0);
    if ((result.data ? result.data : empty)[result.Length() - 1] != L'\\') {
        wchar_t separator[] = L"\\";
        result.Replace(result.Length(), 0, separator, 1);
    }
    if (!IsDirectory(result.data ? result.data : empty))
        CDSApiException::CDSApiException_ThrowFromWin32(badEnvironment);
    return result;
}
// !FUNC 0x0042d970 END

template<int Capacity>
void CDsNarrowConverter<Capacity>::Convert(const wchar_t* source, uint codePage) {
    if (!source) {
        text = 0;
        return;
    }

    int length = lstrlenW(source) + 1;
    int capacity = length * 4;
    ATL::EnsureCapacity(&text, capacity, buffer, Capacity);
    BOOL failed = !WideCharToMultiByte(codePage, 0, source, length, text, capacity, 0, 0);
    if (failed) {
        const DWORD insufficientBuffer = 122;
        if (GetLastError() == insufficientBuffer) {
            capacity = WideCharToMultiByte(codePage, 0, source, length, 0, 0, 0, 0);
            ATL::EnsureCapacity(&text, capacity, buffer, Capacity);
            failed = !WideCharToMultiByte(codePage, 0, source, length, text, capacity, 0, 0);
        }
        if (failed)
            ATL::ThrowWin32ErrorAsHRESULT();
    }
}

// !FUNC 0x004045f0 BEGIN
template void CDsNarrowConverter<128>::Convert(const wchar_t*, uint);
// !FUNC 0x004045f0 END

// !FUNC 0x00437440 BEGIN
template void CDsNarrowConverter<1024>::Convert(const wchar_t*, uint);
// !FUNC 0x00437440 END

// !FUNC 0x0042db60 BEGIN
template void CDsNarrowConverter<0x4000>::Convert(const wchar_t*, uint);
// !FUNC 0x0042db60 END

// !FUNC 0x0042d2f0 BEGIN
int CDsString::ToInt() const {
    return data ? _wtoi(data) : 0;
}
// !FUNC 0x0042d2f0 END

// !FUNC 0x00406390 BEGIN
CDsString& CDsString::Replace(int start, int removed, const CDsString& value) {
    int length = value.Length();
    const wchar_t* text = value.data ? value.data : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004ae414);
    return Replace(start, removed, text, length);
}
// !FUNC 0x00406390 END

// !FUNC 0x0042d5a0 BEGIN
CDsString& CDsString::Replace(int start, int removed, const wchar_t* text, int length) {
    int oldLength = Length();
    if (removed < 0)
        removed = oldLength - start;
    int tail = start + removed;
    if (!length && !removed)
        return *this;

    int newLength = oldLength - removed + length;
    if (data && newLength <= header()->capacity && header()->references == 1) {
        if (tail < oldLength && removed != length)
            memmove(data + start + length, data + tail, (oldLength - tail) * sizeof(wchar_t));
        if (length)
            memmove(data + start, text, length * sizeof(wchar_t));
        if (newLength != oldLength)
            header()->SetLength(newLength);
    } else {
        CDsString replacement(data, newLength, start);
        if (length)
            Runtime::MSVCRT::_wcsncpy(replacement.data + start, const_cast<wchar_t*>(text), length);
        if (tail < oldLength)
            Runtime::MSVCRT::_wcsncpy(replacement.data + start + length, data + tail, oldLength - tail);
        *this = replacement;
    }
    return *this;
}
// !FUNC 0x0042d5a0 END

// !FUNC 0x0042e4e0 BEGIN
/* 42E4E0-42E62B 0014B */
void CDsString::WriteLine(IDSStream* stream, const wchar_t* separator) const {
    stream->WriteBytes(CDsNarrowConversion(c_str()).text, Length());
    int length = static_cast<int>(wcslen(separator ? separator : cdsEmptyString));
    stream->WriteBytes(CDsShortNarrowConversion(separator ? separator : cdsEmptyString).text, length);
}
// !FUNC 0x0042e4e0 END
