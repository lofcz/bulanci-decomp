#include "ATL.h"

// !PROLOGUE BEGIN
#include "Runtime.h"
#include <malloc.h>
// !PROLOGUE END

// !FUNC 0x00401000 BEGIN
void __stdcall ATL::AtlThrow(HRESULT error) {
    throw CAtlException(error);
}
// !FUNC 0x00401000 END

// !FUNC 0x00401060 BEGIN
void ATL::EnsureWideCapacity(wchar_t** text, int length, wchar_t* buffer, int capacity) {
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
            wchar_t* resized = static_cast<wchar_t*>(Runtime::MSVCRT::_recalloc(*text, length, sizeof(wchar_t)));
            if (!resized)
                AtlThrow(outOfMemory);
            *text = resized;
        } else {
            free(*text);
            *text = buffer;
        }
    } else if (length > capacity) {
        *text = static_cast<wchar_t*>(Runtime::MSVCRT::_calloc(length, sizeof(wchar_t)));
    } else {
        *text = buffer;
    }
    if (!*text)
        AtlThrow(outOfMemory);
}
// !FUNC 0x00401060 END

// !FUNC 0x00428886 BEGIN
/* 428886-4288EB 00065 */
uint ATL::_AtlGetThreadACPFake() { STUB_BODY(); return 0; }
// !FUNC 0x00428886 END

// !FUNC 0x004288ef BEGIN
/* 4288EF-428953 00064 */
uint ATL::_AtlGetThreadACPThunk() { STUB_BODY(); return 0; }
// !FUNC 0x004288ef END

