#include "CKeybShow.h"
#include "CButton.h"
#include "CStaticText.h"
#include <string.h>
#include "CDSClassRegistry.h"

extern "C" const uchar localizedScanCodes[6];
extern "C" const uint bindingLabelIndices[6];
extern "C" const wchar_t* const scanCodeNames[256];

// !FUNC 0x0047b740 BEGIN
ClassRegEntry keybShowClass(0x7e9, reinterpret_cast<ClassRegEntry*>(&DAT_004b335c), CKeybShow::CreateObject);
// !FUNC 0x0047b740 END

// !FUNC 0x0047e0b0 BEGIN
// VC8 generates the cleanup for keybShowClass.
// !FUNC 0x0047e0b0 END

// !FUNC 0x004224a0 BEGIN
CDsString CKeybShow::BindingLabel(uchar code) {
    for (int i = 0; i < 6; ++i) {
        if (localizedScanCodes[i] == code)
            return PTR_PTR_004afbbc[bindingLabelIndices[i]];
    }
    return scanCodeNames[code];
}
// !FUNC 0x004224a0 END

static inline void AppendBinding(CDsString& text, const CDsString& label) {
    int start = text.Length();
    int length = label.Length();
    const wchar_t* value = label.Data() ? label.Data() : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004ae7a8);
    text.Replace(start, 0, value, length);
}

static inline void AppendBinding(CDsString& text, const wchar_t* separator) {
    int start = text.Length();
    const wchar_t* value = separator ? separator : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004ae7a8);
    text.Replace(start, 0, value, wcslen(value));
}

// !FUNC 0x0040f7d0 BEGIN
CKeybShow::CKeybShow(uchar* bindings) : CWindow(ViewRect(0, 0, 280, 180), true) {
    CDSView_AddChild(new CStaticText(CDSImage::Point(20, 20), PTR_PTR_004afbbc[58], 2, 0x100ae), 0);
    CDsString text;
    for (int i = 0; i < 6; ++i) {
        AppendBinding(text, BindingLabel(bindings[i]));
        if (i < 5)
            AppendBinding(text, L"\n");
    }
    CStaticText* keys = new CStaticText(CDSImage::Point(155, 21), text, 2, 0x100af);
    keys->SetLayout(2, 3);
    CDSView_AddChild(keys, 0);
    CDSView_AddChild(new CButton(CDSImage::Point(100, 140), PTR_PTR_004afbbc[29], 0x8002, true, 20, 0), 0);
    EnableOptions(0xc);
}
// !FUNC 0x0040f7d0 END

// !FUNC 0x0040bbf0 BEGIN
/* 40BBF0-40BBF6 00006 */
char** CKeybShow::GetObjectClassTable() {
    return reinterpret_cast<char**>(&keybShowClass);
}
// !FUNC 0x0040bbf0 END

// !FUNC 0x0040edb0 BEGIN
/* 40EDB0-40EE3D 0008D */
void* CKeybShow::CreateObject() {
    return new CKeybShow;
}
// !FUNC 0x0040edb0 END

