#pragma once

#include <globals.h>
#include <stdarg.h>
#include <malloc.h>

class IDSStream;

static inline const wchar_t* EmptyDsString() {
    static const wchar_t* empty = L"";
    return empty;
}

class CDsString {
    struct Header {
        int length;
        int capacity;
        int references;

        static Header* FromData(wchar_t* text) {
            return reinterpret_cast<Header*>(text) - 1;
        }
        wchar_t* Characters() { return reinterpret_cast<wchar_t*>(this + 1); }

        static wchar_t* Allocate(int capacity, int length);
        void SetLength(int length);
        void Release();
    };

    wchar_t* data;

    Header* header() const { return Header::FromData(data); }
    bool CanReuse(int length) const {
        return data && length <= header()->capacity && header()->references == 1;
    }

    static wchar_t* Allocate(int capacity, int length);
    static wchar_t* Copy(const wchar_t* source, int capacity, int copyLength);
    CDsString& FormatV(const wchar_t* format, va_list& args);
    CDsString(int capacity, int length);
    CDsString(const wchar_t* text, int capacity, int copyLength);
    void Insert(int start, wchar_t character);
    void release() {
        if (data)
            header()->Release();
    }
public:
    enum { BufferLength = 16 * 1024 };
    static const wchar_t* emptyText;

    CDsString() : data(0) {}
    CDsString(const wchar_t* text) : data(0) { Assign(text); }
    CDsString(const CDsString& other) : data(0) { *this = other; }
    ~CDsString() { release(); }

    int Length() const {
        if (data)
            return header()->length;
        return 0;
    }
    wchar_t* Data() const { return data; }
    wchar_t* const& Buffer() const { return data; }
    const wchar_t* c_str() const { return data ? data : EmptyDsString(); }

    int ToInt() const;
    CDsString& Replace(int start, int removed, const wchar_t* text, int length);
    CDsString& Replace(int start, int removed, const CDsString& value);
    CDsString& Format(const wchar_t* format, ...);
    static CDsString FromWin32Error(DWORD error);
    CDsString& Read(IDSStream* stream);
    void Write(IDSStream* stream) const;
    void WriteLine(IDSStream* stream, const wchar_t* separator) const;
    int Compare(const CDsString& other) const;
    void EnsureUnique();
    CDsString& Clear();

    static bool IsDirectory(const wchar_t* path);
    static bool IsFile(const wchar_t* path);
    CDSFileStream* OpenFile(uint mode) const;
    static CDsString TempDirectory();

    CDsString GetPathExtension() const;
    int Compare(const wchar_t* text) const;
    CDsString& operator=(const CDsString& other);
    CDsString& Assign(const wchar_t* text);
    CDsString& Assign(long value);
    int FindLast(wchar_t character, int start = -1) const;
    CDsString Substring(int start, int count = -1) const;
    CDsString& Lower();
    void SplitPath(CDsString* directory, CDsString* name, CDsString* extension) const;
    void SplitDirectory(CDsString* directory, CDsString* name) const;
    CDsString& UpdatePath(const wchar_t* directory, const wchar_t* name);

    CDsString GetDirectory() const;
    CDsString& SetPath(const wchar_t* directory, const wchar_t* name);

    CDsString& ReadNarrow(IDSStream* stream);
    void WriteNarrow(IDSStream* stream) const;
};

STATIC_ASSERT(sizeof(CDsString) == 4);

inline uint CDsThreadCodePage() {
    return getThreadCodePage();
}

template<int Capacity>
class CDsWideConverter {
public:
    wchar_t* text;
    wchar_t buffer[Capacity];
    operator wchar_t*() const { return text; }

    explicit CDsWideConverter(const char* source) : text(buffer) {
        Convert(source, CDsThreadCodePage());
    }
    ~CDsWideConverter() throw() {
        if (text != buffer)
            free(text);
    }
private:
    CDsWideConverter(const CDsWideConverter&);
    CDsWideConverter& operator=(const CDsWideConverter&);
    void Convert(const char* source, uint codePage);
};

typedef CDsWideConverter<128> CDsShortWideConversion;
typedef CDsWideConverter<CDsString::BufferLength> CDsWideConversion;
STATIC_ASSERT(sizeof(CDsShortWideConversion) == 0x104);

template<int Capacity>
class CDsNarrowConverter {
public:
    char* text;
    char buffer[Capacity];

    explicit CDsNarrowConverter(const wchar_t* source) : text(buffer) {
        Convert(source, CDsThreadCodePage());
    }
    ~CDsNarrowConverter() throw() {
        if (text != buffer)
            free(text);
    }
private:
    CDsNarrowConverter(const CDsNarrowConverter&);
    CDsNarrowConverter& operator=(const CDsNarrowConverter&);
    void Convert(const wchar_t* source, uint codePage);
};

typedef CDsNarrowConverter<128> CDsShortNarrowConversion;
typedef CDsNarrowConverter<1024> CDsFontNarrowConversion;
typedef CDsNarrowConverter<CDsString::BufferLength> CDsNarrowConversion;
STATIC_ASSERT(sizeof(CDsShortNarrowConversion) == 0x84);
