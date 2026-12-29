#include "ATL.h"

// !PROLOGUE BEGIN
uint (__stdcall *PTR_AtlGetThreadACPThunk_004afbfc)() = ATL::_AtlGetThreadACPThunk;

struct OSVERSIONINFOA {
    DWORD dwOSVersionInfoSize;
    DWORD dwMajorVersion;
    DWORD dwMinorVersion;
    DWORD dwBuildNumber;
    DWORD dwPlatformId;
    char szCSDVersion[128];
};

extern "C" {
    __declspec(dllimport) DWORD __stdcall GetThreadLocale();
    __declspec(dllimport) int __stdcall GetLocaleInfoA(DWORD locale, DWORD type, char* text, int size);
    __declspec(dllimport) uint __stdcall GetACP();
    __declspec(dllimport) BOOL __stdcall GetVersionExA(OSVERSIONINFOA* info);
    __declspec(dllimport) long __stdcall InterlockedExchange(volatile long* target, long value);
}
// !PROLOGUE END

// !FUNC 0x00428886 BEGIN
/* 428886-4288EB 00065 */
uint __stdcall ATL::_AtlGetThreadACPFake() {
    const DWORD LOCALE_IDEFAULTANSICODEPAGE = 0x1004;
    char digits[7];
    uint codePage = 0;
    DWORD locale = GetThreadLocale();
    if (GetLocaleInfoA(locale, LOCALE_IDEFAULTANSICODEPAGE, digits, sizeof(digits))) {
        for (const char* digit = digits; *digit; ++digit)
            codePage = codePage * 10 + *digit - '0';
    }
    if (!codePage)
        codePage = GetACP();
    return codePage;
}
// !FUNC 0x00428886 END

// !FUNC 0x004288eb BEGIN
uint __stdcall ATL::_AtlGetThreadACP() {
    const uint CP_THREAD_ACP = 3;
    return CP_THREAD_ACP;
}
// !FUNC 0x004288eb END

// !FUNC 0x004288ef BEGIN
/* 4288EF-428953 00064 */
uint __stdcall ATL::_AtlGetThreadACPThunk() {
    const DWORD VER_PLATFORM_WIN32_NT = 2;
    OSVERSIONINFOA version;
    version.dwOSVersionInfoSize = sizeof(version);
    GetVersionExA(&version);
    uint (__stdcall *getCodePage)() =
        version.dwPlatformId == VER_PLATFORM_WIN32_NT && version.dwMajorVersion >= 5
        ? _AtlGetThreadACP : _AtlGetThreadACPFake;
    InterlockedExchange(reinterpret_cast<long*>(&PTR_AtlGetThreadACPThunk_004afbfc),
                        reinterpret_cast<long>(getCodePage));
    return PTR_AtlGetThreadACPThunk_004afbfc();
}
// !FUNC 0x004288ef END
