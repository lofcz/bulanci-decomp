#include "CBulanci.h"

extern "C" __declspec(dllimport) HANDLE __stdcall FindFirstFileW(const wchar_t* pattern, WIN32_FIND_DATAW* data);
extern "C" __declspec(dllimport) BOOL __stdcall FindClose(HANDLE handle);

const wchar_t* emptyFindPattern = L"";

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
