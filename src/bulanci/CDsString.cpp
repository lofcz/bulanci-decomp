#include "CDsString.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "Runtime.h"
#include "IDSStream.h"
#include <string.h>

extern "C" {
    __declspec(dllimport) int __stdcall lstrlenA(const char* text);
    __declspec(dllimport) int __stdcall MultiByteToWideChar(uint codePage, DWORD flags,
        const char* text, int length, wchar_t* output, int capacity);
    __declspec(dllimport) DWORD __stdcall GetLastError();
}

namespace {
uint ThreadCodePage() {
    typedef uint (__stdcall *GetCodePage)();
    return (*reinterpret_cast<GetCodePage*>(&PTR_AtlGetThreadACPThunk_004afbfc))();
}
}

CDsString::StringBytes::StringBytes(uint length) {
    data = static_cast<char*>(reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_MallocOrThrow(length));
}

CDsString::StringBytes::~StringBytes() {
    if (data)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(data);
}

CDsWideConversion::CDsWideConversion(const char* source) : text(buffer) {
    Convert(source, ThreadCodePage());
}

CDsWideConversion::~CDsWideConversion() {
    if (text != buffer)
        Runtime::MSVCRT::_free(text);
}

CDsNarrowConversion::CDsNarrowConversion(const wchar_t* source) : text(buffer) {
    reinterpret_cast<_Globals*>(this)->CDsString_WideToMultiByteBuffer(source, ThreadCodePage());
}

CDsNarrowConversion::~CDsNarrowConversion() {
    if (text != buffer)
        Runtime::MSVCRT::_free(text);
}

void CDsString::release() {
    if (data)
        reinterpret_cast<_Globals*>(header())->CDsStringReleaseHeader();
}

// !PROLOGUE END

// !FUNC 0x00401340 BEGIN
CDsString::~CDsString() {
    release();
}
// !FUNC 0x00401340 END

// !FUNC 0x0042d850 BEGIN
void CDsString::EnsureUnique() {
    if (data && header()->references != 1) {
        wchar_t* replacement = reinterpret_cast<wchar_t*>(_Globals::CDsStringAllocAndCopyWide(
            data, header()->capacity, header()->length));
        reinterpret_cast<_Globals*>(reinterpret_cast<Header*>(replacement) - 1)->CDsStringSetLengthAndTerminate(Length());
        reinterpret_cast<_Globals*>(header())->CDsStringReleaseHeader();
        data = replacement;
    }
}
// !FUNC 0x0042d850 END

// !FUNC 0x0042dc50 BEGIN
CDsString& CDsString::Clear() {
    if (data) {
        EnsureUnique();
        reinterpret_cast<_Globals*>(header())->CDsStringSetLengthAndTerminate(0);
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
        reinterpret_cast<_Globals*>(header())->CDsStringSetLengthAndTerminate(length);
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
void CDsString::Assign(const wchar_t* text) {
    int length = static_cast<int>(wcslen(text ? text : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0)));
    if (data && length <= header()->capacity && header()->references == 1) {
        if (length)
            memcpy(data, text, length * sizeof(wchar_t));
        reinterpret_cast<_Globals*>(header())->CDsStringSetLengthAndTerminate(length);
    } else {
        wchar_t* replacement = reinterpret_cast<wchar_t*>(_Globals::CDsStringAllocAndCopyWide(
            const_cast<wchar_t*>(text), length, length));
        release();
        data = replacement;
    }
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
        result.data = reinterpret_cast<wchar_t*>(_Globals::CDsStringAllocAndCopyWide(data + start, count, count));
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
        reinterpret_cast<_Globals*>(&folder)->CDsStringInsertWide(length, 0, separator, 1);
    }

    const wchar_t* empty = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afce0);
    return *static_cast<CDsString*>(_Globals::CDsStringFormatV(this, L"%s%s",
        folder.data ? folder.data : empty, file.data ? file.data : empty));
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
    Assign(CDsWideConversion(bytes.data).text);
    return *this;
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

// !FUNC 0x0042dab0 BEGIN
void CDsWideConversion::Convert(const char* source, uint codePage) {
    if (!source) {
        text = 0;
        return;
    }

    int length = lstrlenA(source) + 1;
    _Globals::CDsString_EnsureCapacityWide(reinterpret_cast<int*>(&text), length, buffer, 0x4000);
    bool failed = !MultiByteToWideChar(codePage, 0, source, length, text, length);
    if (failed) {
        const DWORD insufficientBuffer = 122;
        if (GetLastError() == insufficientBuffer) {
            int capacity = MultiByteToWideChar(codePage, 0, source, length, 0, 0);
            _Globals::CDsString_EnsureCapacityWide(reinterpret_cast<int*>(&text), capacity, buffer, 0x4000);
            failed = !MultiByteToWideChar(codePage, 0, source, length, text, capacity);
        }
        if (failed)
            _Globals::ThrowWin32ErrorAsHRESULT();
    }
}
// !FUNC 0x0042dab0 END
