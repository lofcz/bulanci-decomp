#include "CDSFileFind.h"

const wchar_t* emptyFilePath = L"";
const wchar_t* emptyFindPattern = L"";

CDSFileFind::CDSFileFind(CDsString pattern)
    : handle(INVALID_HANDLE_VALUE) {
    FindFirst(pattern);
}

CDsString CDSFileFind::GetPath() const {
    CDsString path;
    path.SetPath(FilePathOrEmpty(directory), data.cFileName);
    return path;
}

void CDSFileFind::Close() {
    if (handle != INVALID_HANDLE_VALUE)
        FindClose(handle);
}

void CDSFileFind::FindFirst(CDsString pattern) {
    Close();
    const wchar_t* name = pattern.Data() ? pattern.Data() : emptyFindPattern;
    handle = FindFirstFileW(name, &data);
    found = handle != INVALID_HANDLE_VALUE;
    if (found)
        directory = pattern.GetDirectory();
}
