#ifndef BULANCI_CDS_STRING_H
#define BULANCI_CDS_STRING_H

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

        // !DECL 0x0042d350 BEGIN
        static wchar_t* Allocate(int capacity, int length);
        // !DECL 0x0042d350 END
        // !DECL 0x0042d3e0 BEGIN
        void SetLength(int length);
        // !DECL 0x0042d3e0 END
        // !DECL 0x0042d2d0 BEGIN
        void Release();
        // !DECL 0x0042d2d0 END
    };

    wchar_t* data;

    Header* header() const { return Header::FromData(data); }
    bool CanReuse(int length) const {
        return data && length <= header()->capacity && header()->references == 1;
    }

    // !DECL 0x0042d390 BEGIN
    static wchar_t* Allocate(int capacity, int length);
    // !DECL 0x0042d390 END
    // !DECL 0x0042d3a0 BEGIN
    static wchar_t* Copy(const wchar_t* source, int capacity, int copyLength);
    // !DECL 0x0042d3a0 END
    // !DECL 0x0042d710 BEGIN
    CDsString& FormatV(const wchar_t* format, va_list& args);
    // !DECL 0x0042d710 END
    CDsString(int capacity, int length);
    CDsString(const wchar_t* text, int capacity, int copyLength);
    void Insert(int start, wchar_t character);
    void release() {
        if (data)
            header()->Release();
    }

public:
    enum { BufferLength = 16 * 1024 };

    CDsString() : data(0) {}
    // !DECL 0x00401190 BEGIN
    CDsString(const wchar_t* text) : data(0) { Assign(text); }
    // !DECL 0x00401190 END
    // !DECL 0x004011b0 BEGIN
    CDsString(const CDsString& other) : data(0) { *this = other; }
    // !DECL 0x004011b0 END
    // !DECL 0x00401340 BEGIN
    ~CDsString() { release(); }
    // !DECL 0x00401340 END

    int Length() const {
        if (data)
            return header()->length;
        return 0;
    }
    wchar_t* Data() const { return data; }
    wchar_t* const& Buffer() const { return data; }
    const wchar_t* c_str() const { return data ? data : EmptyDsString(); }

    // !DECL 0x0042d2f0 BEGIN
    int ToInt() const;
    // !DECL 0x0042d2f0 END
    // !DECL 0x0042d5a0 BEGIN
    CDsString& Replace(int start, int removed, const wchar_t* text, int length);
    // !DECL 0x0042d5a0 END
    // !DECL 0x00406390 BEGIN
    CDsString& Replace(int start, int removed, const CDsString& value);
    // !DECL 0x00406390 END
    // !DECL 0x0042d770 BEGIN
    CDsString& Format(const wchar_t* format, ...);
    // !DECL 0x0042d770 END
    // !DECL 0x00434bd0 BEGIN
    static CDsString FromWin32Error(DWORD error);
    // !DECL 0x00434bd0 END
    // !DECL 0x0042e140 BEGIN
    CDsString& Read(IDSStream* stream);
    // !DECL 0x0042e140 END
    // !DECL 0x0042d440 BEGIN
    void Write(IDSStream* stream) const;
    // !DECL 0x0042d440 END
    // !DECL 0x0042e4e0 BEGIN
    void WriteLine(IDSStream* stream, const wchar_t* separator) const;
    // !DECL 0x0042e4e0 END
    // !DECL 0x0042d7a0 BEGIN
    int Compare(const CDsString& other) const;
    // !DECL 0x0042d7a0 END
    // !DECL 0x0042d850 BEGIN
    void EnsureUnique();
    // !DECL 0x0042d850 END
    // !DECL 0x0042dc50 BEGIN
    CDsString& Clear();
    // !DECL 0x0042dc50 END

    // !DECL 0x0042d310 BEGIN
    static bool IsDirectory(const wchar_t* path);
    // !DECL 0x0042d310 END
    // !DECL 0x0042d330 BEGIN
    static bool IsFile(const wchar_t* path);
    // !DECL 0x0042d330 END
    // !DECL 0x0042d8c0 BEGIN
    CDSFileStream* OpenFile(uint mode) const;
    // !DECL 0x0042d8c0 END
    // !DECL 0x0042d970 BEGIN
    static CDsString TempDirectory();
    // !DECL 0x0042d970 END

    // !DECL 0x00401350 BEGIN
    CDsString GetPathExtension() const;
    // !DECL 0x00401350 END
    // !DECL 0x0042d3f0 BEGIN
    int Compare(const wchar_t* text) const;
    // !DECL 0x0042d3f0 END
    // !DECL 0x0042d490 BEGIN
    CDsString& operator=(const CDsString& other);
    // !DECL 0x0042d490 END
    // !DECL 0x0042d510 BEGIN
    CDsString& Assign(const wchar_t* text);
    // !DECL 0x0042d510 END
    // !DECL 0x0042d8a0 BEGIN
    CDsString& Assign(long value);
    // !DECL 0x0042d8a0 END
    // !DECL 0x0042d7b0 BEGIN
    int FindLast(wchar_t character, int start = -1) const;
    // !DECL 0x0042d7b0 END
    // !DECL 0x0042d7f0 BEGIN
    CDsString Substring(int start, int count = -1) const;
    // !DECL 0x0042d7f0 END
    // !DECL 0x0042dc30 BEGIN
    CDsString& Lower();
    // !DECL 0x0042dc30 END
    // !DECL 0x0042dc70 BEGIN
    void SplitPath(CDsString* directory, CDsString* name, CDsString* extension) const;
    // !DECL 0x0042dc70 END
    // !DECL 0x0042dec0 BEGIN
    void SplitDirectory(CDsString* directory, CDsString* name) const;
    // !DECL 0x0042dec0 END
    // !DECL 0x0042dfc0 BEGIN
    CDsString& UpdatePath(const wchar_t* directory, const wchar_t* name);
    // !DECL 0x0042dfc0 END

    // !DECL 0x0042e0e0 BEGIN
    CDsString GetDirectory() const;
    // !DECL 0x0042e0e0 END
    // !DECL 0x0042e230 BEGIN
    CDsString& SetPath(const wchar_t* directory, const wchar_t* name);
    // !DECL 0x0042e230 END

    // !DECL 0x0042e2f0 BEGIN
    CDsString& ReadNarrow(IDSStream* stream);
    // !DECL 0x0042e2f0 END
    // !DECL 0x0042e400 BEGIN
    void WriteNarrow(IDSStream* stream) const;
    // !DECL 0x0042e400 END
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

    // !DECL 0x00401d00 BEGIN
    explicit CDsWideConverter(const char* source) : text(buffer) {
        Convert(source, CDsThreadCodePage());
    }
    // !DECL 0x00401d00 END
    ~CDsWideConverter() throw() {
        if (text != buffer)
            free(text);
    }
private:
    CDsWideConverter(const CDsWideConverter&);
    CDsWideConverter& operator=(const CDsWideConverter&);
    void Convert(const char* source, uint codePage);
};

// !DECL 0x00401290 BEGIN
typedef CDsWideConverter<128> CDsShortWideConversion;
// !DECL 0x00401290 END
// !DECL 0x0042dab0 BEGIN
typedef CDsWideConverter<CDsString::BufferLength> CDsWideConversion;
// !DECL 0x0042dab0 END
STATIC_ASSERT(sizeof(CDsShortWideConversion) == 0x104);

template<int Capacity>
class CDsNarrowConverter {
public:
    char* text;
    char buffer[Capacity];

    explicit CDsNarrowConverter(const wchar_t* source) : text(buffer) {
        Convert(source, CDsThreadCodePage());
    }
    // !DECL 0x004045d0 BEGIN
    ~CDsNarrowConverter() throw() {
        if (text != buffer)
            free(text);
    }
    // !DECL 0x004045d0 END
private:
    CDsNarrowConverter(const CDsNarrowConverter&);
    CDsNarrowConverter& operator=(const CDsNarrowConverter&);
    void Convert(const wchar_t* source, uint codePage);
};

// !DECL 0x004045f0 BEGIN
typedef CDsNarrowConverter<128> CDsShortNarrowConversion;
// !DECL 0x004045f0 END
// !DECL 0x00437440 BEGIN
typedef CDsNarrowConverter<1024> CDsFontNarrowConversion;
// !DECL 0x00437440 END
// !DECL 0x0042db60 BEGIN
typedef CDsNarrowConverter<CDsString::BufferLength> CDsNarrowConversion;
// !DECL 0x0042db60 END
STATIC_ASSERT(sizeof(CDsShortNarrowConversion) == 0x84);

#endif
