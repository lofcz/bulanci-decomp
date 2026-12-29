#include "CBulanci.h"

// !PROLOGUE BEGIN
extern "C" __declspec(dllimport) HANDLE __stdcall FindFirstFileW(const wchar_t*, WIN32_FIND_DATAW*);
extern "C" __declspec(dllimport) BOOL __stdcall FindClose(HANDLE handle);
const HANDLE INVALID_HANDLE_VALUE = reinterpret_cast<HANDLE>(-1);
const wchar_t* emptyFindPattern = L"";
// !PROLOGUE END

// !FUNC 0x004331e0 BEGIN
/* 4331E0-4331F3 00013 */
void CDSFileFind::Close() {
    if (handle != INVALID_HANDLE_VALUE)
        FindClose(handle);
}
// !FUNC 0x004331e0 END

// !FUNC 0x00433320 BEGIN
/* 433320-4333DA 000BA */
void CDSFileFind::FindFirst(CDsString pattern) {
    Close();
    const wchar_t* name = pattern.Data();
    if (!name)
        name = emptyFindPattern;
    handle = FindFirstFileW(name, &data);
    found = handle != INVALID_HANDLE_VALUE;
    if (found)
        directory = pattern.GetDirectory();
}
// !FUNC 0x00433320 END
