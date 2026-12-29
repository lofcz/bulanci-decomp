#ifndef BULANCI_CDS_STRING_H
#define BULANCI_CDS_STRING_H

#include <globals.h>

class IDSStream;

class CDsString {
    struct Header {
        int length;
        int capacity;
        int references;
    };
    wchar_t* data;

    Header* header() const { return reinterpret_cast<Header*>(data) - 1; }
    void release();
public:
    CDsString() : data(0) {}
    CDsString(const wchar_t* text) : data(0) { Assign(text); }
    CDsString(const CDsString& other);
    ~CDsString();

    int Length() const { return data ? header()->length : 0; }
    void EnsureUnique();
    CDsString& Clear();

// !DECL 0x00401350 BEGIN
    CDsString GetPathExtension() const;
// !DECL 0x00401350 END
// !DECL 0x0042d3f0 BEGIN
    int Compare(const wchar_t* text) const;
// !DECL 0x0042d3f0 END
    CDsString& operator=(const CDsString& other);
// !DECL 0x0042d510 BEGIN
    void Assign(const wchar_t* text);
// !DECL 0x0042d510 END
// !DECL 0x0042d7b0 BEGIN
    int FindLast(wchar_t character, int start) const;
// !DECL 0x0042d7b0 END
// !DECL 0x0042d7f0 BEGIN
    CDsString Substring(int start, int count) const;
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
// !DECL 0x0042e0e0 BEGIN
    CDsString GetDirectory() const;
// !DECL 0x0042e0e0 END
// !DECL 0x0042e2f0 BEGIN
    CDsString& ReadNarrow(IDSStream* stream);
// !DECL 0x0042e2f0 END
// !DECL 0x0042e400 BEGIN
    void WriteNarrow(IDSStream* stream) const;
// !DECL 0x0042e400 END
};

STATIC_ASSERT(sizeof(CDsString) == 4);

#endif
