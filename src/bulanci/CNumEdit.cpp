#include "CNumEdit.h"

// !FUNC 0x004031a0 BEGIN
/* 4031A0-4031AF 0000F */
uchar CNumEdit::CNumEdit_GetValue(int* param_1) {
    int val = value;
    *param_1 = val;
    return static_cast<uchar>(val);
}
// !FUNC 0x004031a0 END

// !FUNC 0x00404550 BEGIN
/* 404550-404587 00037 */
bool CNumEdit::CNumEdit_ValidateRange(ushort command) {
    if ((flags & 1) && command == 0x8002)
        return value >= minimum && value <= maximum;
    return true;
}
// !FUNC 0x00404550 END

// !FUNC 0x00406290 BEGIN
/* 406290-4062F7 00067 */
uint CNumEdit::CNumEdit_OnTextChanged(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00406290 END

// !FUNC 0x00406750 BEGIN
/* 406750-406756 00006 */
uchar* CNumEdit::CNumEdit_GetTypeDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b3414);
}
// !FUNC 0x00406750 END

// !FUNC 0x00407220 BEGIN
/* 407220-4072AD 0008D */
uchar CNumEdit::CNumEdit_OnFocusOut(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00407220 END

// !FUNC 0x004073e0 BEGIN
/* 4073E0-40745B 0007B */
uint* CNumEdit::CNumEdit_Allocate() { STUB_BODY(); return 0; }
// !FUNC 0x004073e0 END

// !FUNC 0x00407de0 BEGIN
/* 407DE0-407DFC 0001C */
uchar CNumEdit::CNumEdit_AdjustorThunk04_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00407de0 END

// !FUNC 0x00407e00 BEGIN
/* 407E00-407E0F 0000F */
uchar CNumEdit::CNumEdit_vDtor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00407e00 END

// !FUNC 0x0042d2f0 BEGIN
/* 42D2F0-42D303 00013 */
int CNumEdit::CNumEdit_ParseDecimalValue() {
    // ECX points at the string handle, not the enclosing edit control.
    wchar_t* text = *reinterpret_cast<wchar_t**>(this);
    return text ? CNumEdit_ParseWideDigits(text) : 0;
}
// !FUNC 0x0042d2f0 END

// !FUNC 0x00448ed6 BEGIN
/* 448ED6-448EE7 00011 */
#pragma optimize("s", on)
__declspec(noinline) int CNumEdit::CNumEdit_ParseWideDigits(wchar_t* text) {
    return _wcstol(text, 0, 10);
}
#pragma optimize("", on)
// !FUNC 0x00448ed6 END

// !FUNC 0x0044eb1e BEGIN
/* 44EB1E-44ED15 001F7 */
__declspec(noinline) ulong CNumEdit::wcstoxl(localeinfo_struct* param_1, wchar_t* param_2, wchar_t** param_3, int param_4, int param_5) { STUB_BODY(); return 0; }
// !FUNC 0x0044eb1e END

// !FUNC 0x0044ed15 BEGIN
/* 44ED15-44ED3E 00029 */
#pragma optimize("s", on)
#pragma optimize("y", off)
__declspec(noinline) long CNumEdit::_wcstol(wchar_t* text, wchar_t** end, int base) {
    if (!*reinterpret_cast<int*>(&DAT_004b8aec))
        return wcstoxl(reinterpret_cast<localeinfo_struct*>(&PTR_DAT_004b17a8), text, end, base, 0);
    return wcstoxl(0, text, end, base, 0);
}
#pragma optimize("", on)
// !FUNC 0x0044ed15 END

// !FUNC 0x0044ed3e BEGIN
/* 44ED3E-44EDC0 00082 */
int CNumEdit::_iswctype_l(int param_1, int param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0044ed3e END

// !FUNC 0x00451606 BEGIN
/* 451606-451788 00182 */
#pragma optimize("s", on)
int CNumEdit::_wchartodigit(ushort ch) {
    if (ch < '0')
        return -1;
    if (ch < '0' + 10)
        return ch - '0';

    // Decimal blocks recognized by this version of the CRT, in code point order.
#define DECIMAL_BLOCK(first) do { \
    if (ch < (first)) return -1; \
    if (ch < (first) + 10) return ch - (first); \
} while (0)
    if (ch < 0xff10) {
        DECIMAL_BLOCK(0x0660);
        DECIMAL_BLOCK(0x06f0);
        DECIMAL_BLOCK(0x0966);
        DECIMAL_BLOCK(0x09e6);
        DECIMAL_BLOCK(0x0a66);
        DECIMAL_BLOCK(0x0ae6);
        DECIMAL_BLOCK(0x0b66);
        DECIMAL_BLOCK(0x0c66);
        DECIMAL_BLOCK(0x0ce6);
        DECIMAL_BLOCK(0x0d66);
        DECIMAL_BLOCK(0x0e50);
        DECIMAL_BLOCK(0x0ed0);
        DECIMAL_BLOCK(0x0f20);
        DECIMAL_BLOCK(0x1040);
        DECIMAL_BLOCK(0x17e0);
        DECIMAL_BLOCK(0x1810);
    } else {
        return ch < 0xff1a ? ch - 0xff10 : -1;
    }
#undef DECIMAL_BLOCK
    return -1;
}
#pragma optimize("", on)
// !FUNC 0x00451606 END

// !FUNC 0x004522a9 BEGIN
/* 4522A9-4524CD 00224 */
int CNumEdit::_crtGetStringTypeW_stat(localeinfo_struct* param_1, ulong param_2, wchar_t* param_3, int param_4, ushort* param_5, int param_6, int param_7) { STUB_BODY(); return 0; }
// !FUNC 0x004522a9 END

// !FUNC 0x004524cd BEGIN
/* 4524CD-45250B 0003E */
uchar CNumEdit::_crtGetStringTypeW(localeinfo_struct* param_1, ulong param_2, wchar_t* param_3, int param_4, ushort* param_5, int param_6, int param_7) { STUB_BODY(); return 0; }
// !FUNC 0x004524cd END

