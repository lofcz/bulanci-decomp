#include "ATL.h"

// !PROLOGUE BEGIN
#include "Runtime.h"
#include <malloc.h>

extern "C" __declspec(dllimport) DWORD __stdcall GetLastError();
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
            Character* resized = static_cast<Character*>(Runtime::MSVCRT::_recalloc(*text, length, sizeof(Character)));
            if (!resized)
                AtlThrow(outOfMemory);
            *text = resized;
        } else {
            free(*text);
            *text = buffer;
        }
    } else if (length > capacity) {
        *text = static_cast<Character*>(Runtime::MSVCRT::_calloc(length, sizeof(Character)));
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

// !FUNC 0x00428886 BEGIN
/* 428886-4288EB 00065 */
uint ATL::_AtlGetThreadACPFake() { STUB_BODY(); return 0; }
// !FUNC 0x00428886 END

// !FUNC 0x004288ef BEGIN
/* 4288EF-428953 00064 */
uint ATL::_AtlGetThreadACPThunk() { STUB_BODY(); return 0; }
// !FUNC 0x004288ef END

