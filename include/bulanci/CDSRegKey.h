#pragma once

#include "CDsString.h"

class CDSRegKey {
    enum { InlineValueSize = 2 * 1024 };
    static const wchar_t* emptyText;

    HKEY handle;
    CDsString path;

    CDSRegKey(const CDSRegKey&);
    CDSRegKey& operator=(const CDSRegKey&);
    __declspec(noreturn) void ThrowRegKeyException(LONG error, const wchar_t* name);

public:
    CDSRegKey() : handle(NULL) {}
    CDSRegKey(HKEY root, CDsString subkey, REGSAM access);
    ~CDSRegKey() {
        if (handle)
            Close();
    }

    void Create(HKEY root, CDsString subkey, REGSAM access);
    void Open(HKEY root, CDsString subkey, REGSAM access);
    void Close();

    DWORD ReadDword(const wchar_t* name);
    void WriteDword(const wchar_t* name, DWORD value);
    void ReadBinary(const wchar_t* name, IDSStream* stream);
    void WriteBinary(const wchar_t* name, IDSStream* stream);

    static const wchar_t* TextOrEmpty(const CDsString& value) {
        return value.Data() ? value.Data() : emptyText;
    }
};

STATIC_ASSERT(sizeof(CDSRegKey) == 8);
