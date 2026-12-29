#include "ATL.h"

// !PROLOGUE BEGIN
#include <malloc.h>

extern "C" __declspec(dllimport) DWORD __stdcall GetLastError();

// ATL registrar tokens, PlatformSDK/Include/atl/statreg.h lines 45-51.
// The group at 483C38 also has M (REG_MULTI_SZ). Its member name is inferred.
const wchar_t* const ATL::szStringVal = L"S";
const wchar_t* const ATL::szMultiStringVal = L"M";
const wchar_t* const ATL::szDwordVal = L"D";
const wchar_t* const ATL::szBinaryVal = L"B";
const wchar_t* const ATL::szValToken = L"Val";
const wchar_t* const ATL::szForceRemove = L"ForceRemove";
const wchar_t* const ATL::szNoRemove = L"NoRemove";
const wchar_t* const ATL::szDelete = L"Delete";
// !PROLOGUE END

// !FUNC 0x00401000 BEGIN
void __stdcall ATL::AtlThrow(HRESULT error) {
    throw CAtlException(error);
}
// !FUNC 0x00401000 END

// !FUNC 0x00401020 BEGIN
void ATL::ThrowWin32ErrorAsHRESULT() {
    HRESULT error = GetLastError();
    if (error > 0)
        error = (error & 0xffff) | 0x80070000;
    AtlThrow(error);
}
// !FUNC 0x00401020 END

template<class Character>
void ATL::EnsureCapacity(Character** text, int length, Character* buffer, int capacity) {
    const HRESULT invalidArgument = 0x80070057;
    const HRESULT outOfMemory = 0x8007000e;
    if (!text)
        AtlThrow(invalidArgument);
    if (length < 0)
        AtlThrow(invalidArgument);
    if (!buffer)
        AtlThrow(invalidArgument);

    if (*text != buffer) {
        if (length > capacity) {
            Character* resized = static_cast<Character*>(_recalloc(*text, length, sizeof(Character)));
            if (!resized)
                AtlThrow(outOfMemory);
            *text = resized;
        } else {
            free(*text);
            *text = buffer;
        }
    } else if (length > capacity) {
        *text = static_cast<Character*>(calloc(length, sizeof(Character)));
    } else {
        *text = buffer;
    }
    if (!*text)
        AtlThrow(outOfMemory);
}

// !FUNC 0x00401060 BEGIN
template void ATL::EnsureCapacity<wchar_t>(wchar_t**, int, wchar_t*, int);
// !FUNC 0x00401060 END

// !FUNC 0x004031b0 BEGIN
template void ATL::EnsureCapacity<char>(char**, int, char*, int);
// !FUNC 0x004031b0 END
