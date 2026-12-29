#ifndef _A_T_L
#define _A_T_L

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

	// !DECL 0x00401000 BEGIN
	static void __stdcall AtlThrow(HRESULT error);
	// !DECL 0x00401000 END
	// !DECL 0x00401020 BEGIN
	static void ThrowWin32ErrorAsHRESULT();
	// !DECL 0x00401020 END

	template<class Character>
	static void EnsureCapacity(Character** text, int length, Character* buffer, int capacity);

	// !DECL 0x00428886 BEGIN
	static uint __stdcall _AtlGetThreadACPFake();
	// !DECL 0x00428886 END
	// !DECL 0x004288eb BEGIN
	static uint __stdcall _AtlGetThreadACP();
	// !DECL 0x004288eb END
	// !DECL 0x004288ef BEGIN
	static uint __stdcall _AtlGetThreadACPThunk();
	// !DECL 0x004288ef END
};

#endif
