#pragma once

#include <globals.h>

class ATL {
public:
    static const wchar_t* const szStringVal;
    static const wchar_t* const szMultiStringVal;
    static const wchar_t* const szDwordVal;
    static const wchar_t* const szBinaryVal;
    static const wchar_t* const szValToken;
    static const wchar_t* const szForceRemove;
    static const wchar_t* const szNoRemove;
    static const wchar_t* const szDelete;

    class CAtlException {
    public:
        HRESULT result;
        explicit CAtlException(HRESULT error) : result(error) {}
    };

    static void __stdcall AtlThrow(HRESULT error);
    static void ThrowWin32ErrorAsHRESULT();

    template<class Character>
    static void EnsureCapacity(Character** text, int length, Character* buffer, int capacity);

    static uint (__stdcall *getThreadCodePage)();
    static uint __stdcall _AtlGetThreadACPFake();
    static uint __stdcall _AtlGetThreadACP();
    static uint __stdcall _AtlGetThreadACPThunk();
};
