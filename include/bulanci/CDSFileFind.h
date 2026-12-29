#pragma once

#include "CDsString.h"

extern const wchar_t* emptyFilePath;

inline const wchar_t* FilePathOrEmpty(const CDsString& path) {
    return path.Buffer() ? path.Buffer() : emptyFilePath;
}

STATIC_ASSERT(sizeof(WIN32_FIND_DATAW) == 0x250);

class CDSFileFind {
    CDsString directory;
    WIN32_FIND_DATAW data;
    HANDLE handle;
    bool found;
public:
    bool Found() const { return found; }
    void Next() { found = FindNextFileW(handle, &data) != 0; }
    void Close();
    ~CDSFileFind() { Close(); }
    explicit CDSFileFind(CDsString pattern);
    CDsString GetPath() const;
    void FindFirst(CDsString pattern);
};
