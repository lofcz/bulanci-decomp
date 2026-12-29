#include "CKeybShow.h"
#include "CListBox.h"
#include "CButton.h"
#include "CStaticText.h"
#include "GameResource.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDSAudioBank.h"
#include "CDirectKeyb.h"
#include "GameEvent.h"
#include <limits.h>
#include <string.h>

const wchar_t* CKeybShow::scanCodeNames[UCHAR_MAX + 1] = {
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

uchar CKeybShow::localizedVirtualKeys[] = {
    VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_SPACE,
    VK_NUMPAD1, VK_NUMPAD0, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6, VK_NUMPAD8
};
uchar CKeybShow::localizedScanCodes[] = {
    DIK_LEFT, DIK_RIGHT, DIK_UP, DIK_DOWN, DIK_SPACE,
    DIK_NUMPAD1, DIK_NUMPAD0, DIK_NUMPAD4, DIK_NUMPAD5, DIK_NUMPAD6, DIK_NUMPAD8
};
uint CKeybShow::bindingLabelIndices[] = {
    GameText::LeftArrow, GameText::RightArrow, GameText::UpArrow, GameText::DownArrow,
    GameText::Spacebar, GameText::NumPad1, GameText::NumPad0, GameText::NumPad4,
    GameText::NumPad5, GameText::NumPad6, GameText::NumPad8
};

ClassRegEntry CKeybShow::classInfo(ClassId, &CWindow::classInfo, CreateObject);

CDsString CKeybShow::BindingLabel(uchar scanCode) {
    STATIC_ASSERT(_countof(localizedVirtualKeys) == _countof(localizedScanCodes));
    STATIC_ASSERT(_countof(localizedScanCodes) == _countof(bindingLabelIndices));
    const int localizedCount = GameText::NumPad1 - GameText::LeftArrow + 1;
    for (int i = 0; i < localizedCount; ++i) {
        if (localizedScanCodes[i] == scanCode)
            return gameTexts[bindingLabelIndices[i]];
    }
    return scanCodeNames[scanCode];
}

static inline void AppendBinding(CDsString& text, const CDsString& label) {
    int start = text.Length();
    int length = label.Length();
    const wchar_t* value = label.Data() ? label.Data() : CListBox::emptyText;
    text.Replace(start, 0, value, length);
}

static inline void AppendBinding(CDsString& text, const wchar_t* separator) {
    int start = text.Length();
    const wchar_t* value = separator ? separator : CListBox::emptyText;
    text.Replace(start, 0, value, wcslen(value));
}

CKeybShow::CKeybShow(uchar* bindings) : CWindow(ViewRect(0, 0, 280, 180), true) {
    const int charSpacing = 2;
    AddChild(new CStaticText(IDSImage::Point(20, 20), gameTexts[GameText::ControlLabels],
                            charSpacing, GameResource::ButtonFont));

    CDsString text;
    for (int i = 0; i < GameAction::Count; ++i) {
        AppendBinding(text, BindingLabel(bindings[i]));
        if (i < GameAction::Count - 1)
            AppendBinding(text, L"\n");
    }

    CStaticText* keys = new CStaticText(IDSImage::Point(155, 21), text, charSpacing, GameResource::DefaultFont);
    keys->SetLayout(charSpacing, 3);
    AddChild(keys);
    AddChild(new CButton(IDSImage::Point(100, 140), gameTexts[GameText::Ok], CDSEventRecord::Accept,
                        true, CDSAudioBank::IconClickSample, NULL));
    EnableOptions(CenterHorizontally | CenterVertically);
}

ClassRegEntry* CKeybShow::GetObjectClassTable() {
    return &classInfo;
}

void* CKeybShow::CreateObject() {
    return new CKeybShow;
}
