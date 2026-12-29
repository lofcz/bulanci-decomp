#include <globals.h>

// Keep the keyboard tables together before CDsString's per-unit empty string.
extern "C" {
const wchar_t* scanCodeNames[256] = {
    L"", L"Esc", L"1", L"2", L"3", L"4", L"5", L"6",
    L"7", L"8", L"9", L"0", L"-", L"=", L"Back", L"Tab",
    L"Q", L"W", L"E", L"R", L"T", L"Y", L"U", L"I",
    L"O", L"P", L"[", L"]", L"Enter", L"Left Ctrl", L"A", L"S",
    L"D", L"F", L"G", L"H", L"J", L"K", L"L", L";",
    L"'", L"`", L"Left Shift", L"BackSlash", L"Z", L"X", L"C", L"V",
    L"B", L"N", L"M", L"),", L".", L"/", L"Right Shift", L"*",
    L"Left Alt", L"Space", L"Capital", L"F1", L"F2", L"F3", L"F4", L"F5",
    L"F6", L"F7", L"F8", L"F9", L"F10", L"NumLock", L"Scroll", L"Num7",
    L"Num8", L"Num9", L"Num -", L"Num4", L"Num5", L"Num6", L"Num +", L"Num1",
    L"Num2", L"Num3", L"Num0", L"Num .", L"", L"", L"", L"F11",
    L"F12", L"", L"", L"", L"", L"", L"", L"",
    L"", L"", L"", L"", L"F13", L"F14", L"F15", L"",
    L"", L"", L"", L"", L"", L"", L"", L"",
    L"Kana", L"", L"", L"", L"", L"", L"", L"",
    L"", L"Convert", L"", L"NoConvert", L"", L"Yen", L"", L"",
    L"", L"", L"", L"", L"", L"", L"", L"",
    L"", L"", L"", L"", L"", L"Num =", L"", L"",
    L"CircumFlex", L"At", L"Color", L"Underline", L"Kanji", L"Stop", L"Ax", L"Unlabeled",
    L"", L"", L"", L"", L"Num Enter", L"Right Ctrl", L"", L"",
    L"", L"", L"", L"", L"", L"", L"", L"",
    L"", L"", L"", L"", L"", L"", L"", L"",
    L"", L"", L"", L"Num ,", L"", L"Num /", L"", L"SysRq",
    L"Right Alt", L"", L"", L"", L"", L"", L"", L"",
    L"", L"", L"", L"", L"", L"Pause", L"", L"Home",
    L"Up", L"PgUp", L"", L"Left", L"", L"Right", L"", L"End",
    L"Down", L"PgDn", L"Insert", L"Delete", L"", L"", L"", L"",
    L"", L"", L"", L"Left Win", L"Right Win", L"Apps", L"Power", L"Sleep",
    L"", L"", L"", L"", L"", L"", L"", L"",
    L"", L"", L"", L"", L"", L"", L"", L"",
    L"", L"", L"", L"", L"", L"", L"", L"",
    L"", L"", L"", L"", L"", L"", L"", L"",
};

// Parallel Win32 and DirectInput keys for gameTexts 66 through 76.
// BindingLabel only translates the first six, ending at Num 1.
uchar localizedVirtualKeys[] = { 0x25, 0x27, 0x26, 0x28, 0x20, 0x61, 0x60, 0x64, 0x65, 0x66, 0x68 };
uchar localizedScanCodes[] = { 0xcb, 0xcd, 0xc8, 0xd0, 0x39, 0x4f, 0x52, 0x4b, 0x4c, 0x4d, 0x48 };
uint bindingLabelIndices[] = { 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76 };
}

#include "CKeybShow.h"
#include "CButton.h"
#include "CStaticText.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include <string.h>

// !FUNC 0x0047b740 BEGIN
ClassRegEntry keybShowClass(0x7e9, &DAT_004b335c, CKeybShow::CreateObject);
// !FUNC 0x0047b740 END

// !FUNC 0x0047e0b0 BEGIN
// VC8 generates the cleanup for keybShowClass.
// !FUNC 0x0047e0b0 END

// !FUNC 0x004224a0 BEGIN
CDsString CKeybShow::BindingLabel(uchar code) {
    for (int i = 0; i < 6; ++i) {
        if (localizedScanCodes[i] == code)
            return gameTexts[bindingLabelIndices[i]];
    }
    return scanCodeNames[code];
}
// !FUNC 0x004224a0 END

static inline void AppendBinding(CDsString& text, const CDsString& label) {
    int start = text.Length();
    int length = label.Length();
    const wchar_t* value = label.c_str();
    text.Replace(start, 0, value, length);
}

static inline void AppendBinding(CDsString& text, const wchar_t* separator) {
    int start = text.Length();
    const wchar_t* value = separator ? separator : cdsEmptyString;
    text.Replace(start, 0, value, wcslen(value));
}

// !FUNC 0x0040f7d0 BEGIN
CKeybShow::CKeybShow(uchar* bindings) : CWindow(ViewRect(0, 0, 280, 180), true) {
    CDSView_AddChild(new CStaticText(CDSImage::Point(20, 20), gameTexts[58], 2, 0x100ae), 0);
    CDsString text;
    for (int i = 0; i < 6; ++i) {
        AppendBinding(text, BindingLabel(bindings[i]));
        if (i < 5)
            AppendBinding(text, L"\n");
    }
    CStaticText* keys = new CStaticText(CDSImage::Point(155, 21), text, 2, 0x100af);
    keys->SetLayout(2, 3);
    CDSView_AddChild(keys, 0);
    CDSView_AddChild(new CButton(CDSImage::Point(100, 140), gameTexts[29], 0x8002, true, 20, 0), 0);
    EnableOptions(0xc);
}
// !FUNC 0x0040f7d0 END

// !FUNC 0x0040bbf0 BEGIN
/* 40BBF0-40BBF6 00006 */
ClassRegEntry* CKeybShow::GetObjectClassTable() {
    return &keybShowClass;
}
// !FUNC 0x0040bbf0 END

// !FUNC 0x0040edb0 BEGIN
/* 40EDB0-40EE3D 0008D */
void* CKeybShow::CreateObject() {
    return new CKeybShow;
}
// !FUNC 0x0040edb0 END

