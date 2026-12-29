#include "ATL.h"

uint (__stdcall *ATL::getThreadCodePage)() = ATL::_AtlGetThreadACPThunk;

uint __stdcall ATL::_AtlGetThreadACPFake() {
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

uint __stdcall ATL::_AtlGetThreadACP() {
    return CP_THREAD_ACP;
}

uint __stdcall ATL::_AtlGetThreadACPThunk() {
    OSVERSIONINFOA version;
    version.dwOSVersionInfoSize = sizeof(version);
    GetVersionExA(&version);
    uint (__stdcall *getCodePage)() =
        version.dwPlatformId == VER_PLATFORM_WIN32_NT && version.dwMajorVersion >= 5
        ? _AtlGetThreadACP : _AtlGetThreadACPFake;
    InterlockedExchange(reinterpret_cast<long*>(&getThreadCodePage),
                        reinterpret_cast<long>(getCodePage));
    return getThreadCodePage();
}
