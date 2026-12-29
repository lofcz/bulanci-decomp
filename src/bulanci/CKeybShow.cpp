#include "CKeybShow.h"
#include "CListBox.h"
#include "CButton.h"
#include "CStaticText.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDSAudioBank.h"
#include "CDirectKeyb.h"
#include "GameEvent.h"
#include <limits.h>
#include <string.h>

extern "C" {
const wchar_t* scanCodeNames[UCHAR_MAX + 1] = {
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

uchar localizedVirtualKeys[] = {
    VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_SPACE,
    VK_NUMPAD1, VK_NUMPAD0, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6, VK_NUMPAD8
};
uchar localizedScanCodes[] = {
    DIK_LEFT, DIK_RIGHT, DIK_UP, DIK_DOWN, DIK_SPACE,
    DIK_NUMPAD1, DIK_NUMPAD0, DIK_NUMPAD4, DIK_NUMPAD5, DIK_NUMPAD6, DIK_NUMPAD8
};
uint bindingLabelIndices[] = {
    GameText::LeftArrow, GameText::RightArrow, GameText::UpArrow, GameText::DownArrow,
    GameText::Spacebar, GameText::NumPad1, GameText::NumPad0, GameText::NumPad4,
    GameText::NumPad5, GameText::NumPad6, GameText::NumPad8
};
}

// !FUNC 0x0047b740 BEGIN
ClassRegEntry keybShowClass(CKeybShow::ClassId, &windowClass, CKeybShow::CreateObject);
// !FUNC 0x0047b740 END

// !FUNC 0x0047e0b0 BEGIN
// !FUNC 0x0047e0b0 END

// !FUNC 0x004224a0 BEGIN
CDsString CKeybShow::BindingLabel(uchar scanCode) {
    const int localizedCount = GameText::NumPad1 - GameText::LeftArrow + 1;
    for (int i = 0; i < localizedCount; ++i) {
        if (localizedScanCodes[i] == scanCode)
            return gameTexts[bindingLabelIndices[i]];
    }
    return scanCodeNames[scanCode];
}
// !FUNC 0x004224a0 END

static inline void AppendBinding(CDsString& text, const CDsString& label) {
    int start = text.Length();
    int length = label.Length();
    const wchar_t* value = label.Data() ? label.Data() : emptyListText;
    text.Replace(start, 0, value, length);
}

static inline void AppendBinding(CDsString& text, const wchar_t* separator) {
    int start = text.Length();
    const wchar_t* value = separator ? separator : emptyListText;
    text.Replace(start, 0, value, wcslen(value));
}

// !FUNC 0x0040f7d0 BEGIN
CKeybShow::CKeybShow(uchar* bindings) : CWindow(ViewRect(0, 0, 280, 180), true) {
    CDSView_AddChild(new CStaticText(IDSImage::Point(20, 20), gameTexts[GameText::ControlLabels],
                                    2, CStaticText::ButtonFont), NULL);

    CDsString text;
    for (int i = 0; i < GameAction::Count; ++i) {
        AppendBinding(text, BindingLabel(bindings[i]));
        if (i < GameAction::Count - 1)
            AppendBinding(text, L"\n");
    }

    CStaticText* keys = new CStaticText(IDSImage::Point(155, 21), text, 2, CStaticText::DefaultFont);
    keys->SetLayout(2, 3);
    CDSView_AddChild(keys, NULL);
    CDSView_AddChild(new CButton(IDSImage::Point(100, 140), gameTexts[GameText::Ok], CDSEventRecord::Accept,
                                true, CDSAudioBank::IconClickSample, NULL), NULL);
    EnableOptions(CenterHorizontally | CenterVertically);
}
// !FUNC 0x0040f7d0 END

// !FUNC 0x0040bbf0 BEGIN
ClassRegEntry* CKeybShow::GetObjectClassTable() {
    return &keybShowClass;
}
// !FUNC 0x0040bbf0 END

// !FUNC 0x0040edb0 BEGIN
void* CKeybShow::CreateObject() {
    return new CKeybShow;
}
// !FUNC 0x0040edb0 END

