#include "CBulanci.h"

// !PROLOGUE BEGIN
extern "C" __declspec(dllimport) HANDLE __stdcall FindFirstFileW(const wchar_t* pattern, WIN32_FIND_DATAW* data);
extern "C" __declspec(dllimport) BOOL __stdcall FindClose(HANDLE handle);

const wchar_t* emptyFindPattern = L"";
// !PROLOGUE END

// !FUNC 0x004331e0 BEGIN
void CDSFileFind::Close() {
    if (handle != INVALID_HANDLE_VALUE)
        FindClose(handle);
}
// !FUNC 0x004331e0 END

// !FUNC 0x00433320 BEGIN
void CDSFileFind::FindFirst(CDsString pattern) {
    Close();
    const wchar_t* name = pattern.Data() ? pattern.Data() : emptyFindPattern;
    handle = FindFirstFileW(name, &data);
    found = handle != INVALID_HANDLE_VALUE;
    if (found)
        directory = pattern.GetDirectory();
}
// !FUNC 0x00433320 END
