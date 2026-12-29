#include "CDsString.h"
#include "CDSAllocator.h"
#include "CDSHeapBuffer.h"
#include "ATL.h"
#include "IDSStream.h"
#include "CDSFileStream.h"
#include "CDSApiException.h"
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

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

inline CDsString::CDsString(const wchar_t* text, int capacity, int copyLength)
    : data(Copy(text, capacity, copyLength)) {}

inline void CDsString::Insert(int start, wchar_t character) {
    wchar_t text[] = { character, 0 };
    Replace(start, 0, text, 1);
}

void CDsString::Header::Release() {
    if (--references == 0)
        dsAllocator.Free(this);
}

wchar_t* CDsString::Header::Allocate(int capacity, int length) {
    if (!capacity)
        return 0;
    Header* block = static_cast<Header*>(dsAllocator.Allocate(
        sizeof(Header) + (capacity + 1) * sizeof(wchar_t)));
    block->capacity = capacity;
    block->references = 1;
    block->length = length;
    wchar_t* text = block->Characters();
    text[length] = 0;
    return text;
}

wchar_t* CDsString::Allocate(int capacity, int length) {
    return Header::Allocate(capacity, length);
}

wchar_t* CDsString::Copy(const wchar_t* source, int capacity, int copyLength) {
    wchar_t* text = Header::Allocate(capacity, capacity);
    if (source && copyLength)
        memcpy(text, source, copyLength * sizeof(wchar_t));
    return text;
}

void CDsString::Header::SetLength(int count) {
    length = count;
    Characters()[count] = 0;
}

CDsString& CDsString::FormatV(const wchar_t* format, va_list& args) {
    wchar_t text[BufferLength];
    _vswprintf(text, format, args);
    Assign(text);
    return *this;
}

CDsString& CDsString::Assign(long value) {
    return Format(L"%ld", value);
}

CDsString& CDsString::Format(const wchar_t* format, ...) {
    va_list args;
    va_start(args, format);
    FormatV(format, args);
    va_end(args);
    return *this;
}

CDsString CDsString::FromWin32Error(DWORD error) {
    wchar_t* message;
    FormatMessageW(FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_IGNORE_INSERTS |
                   FORMAT_MESSAGE_FROM_SYSTEM, NULL, error, LANG_USER_DEFAULT,
                   reinterpret_cast<wchar_t*>(&message), 0, NULL);
    CDsString result(message);
    LocalFree(message);
    return result;
}

int CDsString::Compare(const CDsString& other) const {
    return Compare(other.data);
}

void CDsString::Write(IDSStream* stream) const {
    int length = Length();
    stream->WriteBytes(&length, sizeof(length));
    if (length)
        stream->WriteBytes(data, length * sizeof(wchar_t));
}

CDsString& CDsString::Read(IDSStream* stream) {
    int length;
    stream->ReadBytes(&length, sizeof(length));
    if (!length)
        return Clear();
    if (CanReuse(length)) {
        stream->ReadBytes(data, length * sizeof(wchar_t));
        header()->SetLength(length);
    } else {
        CDsString replacement(length, length);
        stream->ReadBytes(replacement.data, length * sizeof(wchar_t));
        *this = replacement;
    }
    return *this;
}

void CDsString::EnsureUnique() {
    if (data && header()->references != 1) {
        wchar_t* replacement = Copy(data, header()->capacity, header()->length);
        Header::FromData(replacement)->SetLength(Length());
        header()->Release();
        data = replacement;
    }
}

CDsString& CDsString::Clear() {
    if (data) {
        EnsureUnique();
        header()->SetLength(0);
    }
    return *this;
}

CDsString CDsString::GetPathExtension() const {
    CDsString extension;
    SplitPath(0, 0, &extension);
    return extension;
}

int CDsString::Compare(const wchar_t* text) const {
    return wcscmp(c_str(), text ? text : EmptyDsString());
}

CDsString& CDsString::operator=(const CDsString& other) {
    int length = other.Length();
    if (CanReuse(length)) {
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

CDsString& CDsString::Assign(const wchar_t* text) {
    int length = static_cast<int>(wcslen(text ? text : EmptyDsString()));
    if (CanReuse(length)) {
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

int CDsString::FindLast(wchar_t character, int start) const {
    int length = Length();
    if (start < 0)
        start = length - 1;
    for (; start >= 0; --start)
        if (data[start] == character)
            return start;
    return -1;
}

CDsString CDsString::Substring(int start, int count) const {
    int length = Length();
    if (count < 0)
        count = length - start;
    if (count > length - start)
        count = length - start;
    if (count <= 0)
        return CDsString();
    return CDsString(data + start, count, count);
}

CDsString& CDsString::Lower() {
    if (data) {
        EnsureUnique();
        _wcslwr(data);
    }
    return *this;
}

void CDsString::SplitPath(CDsString* directory, CDsString* name, CDsString* extension) const {
    int slash = -1;
    int dot = -1;
    if (directory || name)
        slash = FindLast(L'\\');
    if (name || extension)
        dot = FindLast(L'.');

    if (slash >= 0) {
        if (directory)
            *directory = Substring(0, slash);
        if (dot >= 0) {
            if (name)
                *name = Substring(slash + 1, dot - slash - 1);
            if (extension)
                *extension = Substring(dot + 1);
            return;
        }
        if (name)
            *name = Substring(slash + 1);
        if (extension)
            extension->Clear();
        return;
    }

    if (directory)
        directory->Clear();
    if (dot >= 0) {
        if (name)
            *name = Substring(0, dot);
        if (extension)
            *extension = Substring(dot + 1);
        return;
    }
    if (name)
        *name = *this;
    if (extension)
        extension->Clear();
}

void CDsString::SplitDirectory(CDsString* directory, CDsString* name) const {
    int slash = FindLast(L'\\');
    if (slash >= 0) {
        if (directory)
            *directory = Substring(0, slash);
        if (name)
            *name = Substring(slash + 1);
    } else {
        if (directory)
            directory->Clear();
        if (name)
            *name = *this;
    }
}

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
        folder.Insert(length, L'\\');
    }

    return Format(L"%s%s", folder.c_str(), file.c_str());
}

CDsString CDsString::GetDirectory() const {
    CDsString directory;
    SplitDirectory(&directory, 0);
    return directory;
}

CDsString& CDsString::SetPath(const wchar_t* directory, const wchar_t* name) {
    CDsString folder(directory);
    CDsString file(name);
    return UpdatePath(folder.c_str(), file.c_str());
}

CDsString& CDsString::ReadNarrow(IDSStream* stream) {
    uint length;
    stream->ReadBytes(&length, sizeof(length));
    if (!length)
        return Clear();

    CDSHeapBuffer bytes(length + 1);
    char* text = reinterpret_cast<char*>(bytes.get());
    stream->ReadBytes(text, length);
    text[length] = 0;
    return Assign(CDsWideConversion(text));
}

void CDsString::WriteNarrow(IDSStream* stream) const {
    uint length = Length();
    stream->WriteBytes(&length, sizeof(length));
    if (length)
        stream->WriteBytes(CDsNarrowConversion(c_str()).text, length);
}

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
        if (GetLastError() == ERROR_INSUFFICIENT_BUFFER) {
            int capacity = MultiByteToWideChar(codePage, 0, source, length, 0, 0);
            ATL::EnsureCapacity(&text, capacity, buffer, Capacity);
            failed = !MultiByteToWideChar(codePage, 0, source, length, text, capacity);
        }
        if (failed)
            ATL::ThrowWin32ErrorAsHRESULT();
    }
}

template void CDsWideConverter<128>::Convert(const char*, uint);

template CDsWideConverter<128>::CDsWideConverter(const char*);

template void CDsWideConverter<CDsString::BufferLength>::Convert(const char*, uint);

bool CDsString::IsDirectory(const wchar_t* path) {
    DWORD attributes = GetFileAttributesW(path);
    if (attributes == INVALID_FILE_ATTRIBUTES)
        return false;
    return (attributes & FILE_ATTRIBUTE_DIRECTORY) ? true : false;
}

bool CDsString::IsFile(const wchar_t* path) {
    DWORD attributes = GetFileAttributesW(path);
    if (attributes == INVALID_FILE_ATTRIBUTES)
        return false;
    return (attributes & FILE_ATTRIBUTE_DIRECTORY) ? false : true;
}

CDSFileStream* CDsString::OpenFile(uint mode) const {
    CDSStreamReference<CDSFileStream> file(new CDSFileStream);
    file->Open(*this, mode);
    return file.Detach();
}

CDsString CDsString::TempDirectory() {
    wchar_t path[BufferLength];
    path[0] = 0;
    if (!GetTempPathW(BufferLength, path))
        CDSApiException::CDSApiException_ThrowFromGetLastError();

    CDsString result(path);
    if (!result.Length())
        CDSApiException::CDSApiException_ThrowFromWin32(ERROR_BAD_ENVIRONMENT);
    if (result.c_str()[result.Length() - 1] != L'\\') {
        result.Insert(result.Length(), L'\\');
    }
    if (!IsDirectory(result.c_str()))
        CDSApiException::CDSApiException_ThrowFromWin32(ERROR_BAD_ENVIRONMENT);
    return result;
}

template<int Capacity>
void CDsNarrowConverter<Capacity>::Convert(const wchar_t* source, uint codePage) {
    if (!source) {
        text = 0;
        return;
    }

    int length = lstrlenW(source) + 1;
    const int maxBytesPerCharacter = 4;
    int capacity = length * maxBytesPerCharacter;
    ATL::EnsureCapacity(&text, capacity, buffer, Capacity);
    BOOL failed = !WideCharToMultiByte(codePage, 0, source, length, text, capacity, 0, 0);
    if (failed) {
        if (GetLastError() == ERROR_INSUFFICIENT_BUFFER) {
            capacity = WideCharToMultiByte(codePage, 0, source, length, 0, 0, 0, 0);
            ATL::EnsureCapacity(&text, capacity, buffer, Capacity);
            failed = !WideCharToMultiByte(codePage, 0, source, length, text, capacity, 0, 0);
        }
        if (failed)
            ATL::ThrowWin32ErrorAsHRESULT();
    }
}

template void CDsNarrowConverter<128>::Convert(const wchar_t*, uint);

template void CDsNarrowConverter<1024>::Convert(const wchar_t*, uint);

template void CDsNarrowConverter<CDsString::BufferLength>::Convert(const wchar_t*, uint);

int CDsString::ToInt() const {
    return data ? _wtol(data) : 0;
}

CDsString& CDsString::Replace(int start, int removed, const CDsString& value) {
    int length = value.Length();
    const wchar_t* text = value.data ? value.data : emptyControlText;
    return Replace(start, removed, text, length);
}

CDsString& CDsString::Replace(int start, int removed, const wchar_t* text, int length) {
    int oldLength = Length();
    if (removed < 0)
        removed = oldLength - start;
    int tail = start + removed;
    if (length || removed) {
        int newLength = oldLength - removed + length;
        if (!data || newLength > header()->capacity || header()->references != 1) {
            CDsString replacement(data, newLength, start);
            if (length)
                wcsncpy(replacement.data + start, text, length);
            if (tail < oldLength)
                wcsncpy(replacement.data + start + length, data + tail, oldLength - tail);
            *this = replacement;
        } else {
            if (tail < oldLength && removed != length)
                memmove(data + start + length, data + tail, (oldLength - tail) * sizeof(wchar_t));
            if (length)
                memmove(data + start, text, length * sizeof(wchar_t));
            if (newLength != oldLength)
                header()->SetLength(newLength);
        }
    }
    return *this;
}

void CDsString::WriteLine(IDSStream* stream, const wchar_t* separator) const {
    stream->WriteBytes(CDsNarrowConversion(c_str()).text, Length());
    int length = static_cast<int>(wcslen(separator ? separator : EmptyDsString()));
    stream->WriteBytes(CDsShortNarrowConversion(separator ? separator : EmptyDsString()).text, length);
}
