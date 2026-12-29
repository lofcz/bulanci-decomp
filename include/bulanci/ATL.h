#ifndef _A_T_L
#define _A_T_L

#include <globals.h>

class ATL {
public:
	class CAtlException {
	public:
	    HRESULT result;
	    explicit CAtlException(HRESULT error) : result(error) {}
	};

	// !DECL 0x00401000 BEGIN
	static void __stdcall AtlThrow(HRESULT error);
	// !DECL 0x00401000 END
	// !DECL 0x00401060 BEGIN
	static void EnsureWideCapacity(wchar_t** text, int length, wchar_t* buffer, int capacity);
	// !DECL 0x00401060 END

	// !DECL 0x00428886 BEGIN
	/* 428886 */ uint _AtlGetThreadACPFake();
	// !DECL 0x00428886 END
	// !DECL 0x004288ef BEGIN
	/* 4288EF */ uint _AtlGetThreadACPThunk();
	// !DECL 0x004288ef END
};

#endif
