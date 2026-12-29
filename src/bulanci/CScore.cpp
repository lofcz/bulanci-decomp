#include "CScore.h"
#include "CWindow.h"
#include "CDSView.h"

// !FUNC 0x0040abe0 BEGIN
/* 40ABE0-40AC12 00032 */
uchar CScore::OnKeyPress(char key, char modifiers) {
    if (!modifiers && (key == 27 || key == 13)) {
        reinterpret_cast<CDSView*>(this)->EndModal(0x8003);
        return 1;
    }
    return static_cast<uchar>(reinterpret_cast<CWindow*>(this)->CWindow_OnKeyDownTabEscEnter(key, modifiers));
}
// !FUNC 0x0040abe0 END

// !FUNC 0x0040bdd0 BEGIN
/* 40BDD0-40BDD6 00006 */
uchar* CScore::GetClassIdentifier() {
    return reinterpret_cast<uchar*>(&DAT_004b362c);
}
// !FUNC 0x0040bdd0 END

// !FUNC 0x0040bde0 BEGIN
/* 40BDE0-40BDE8 00008 */
uchar CScore::CScore_ScalarDeletingDtor_thunk_n0x18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040bde0 END

// !FUNC 0x0040bdf0 BEGIN
/* 40BDF0-40BDF8 00008 */
uchar CScore::CScore_ScalarDeletingDtor_thunk_n0x4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040bdf0 END

// !FUNC 0x0040be00 BEGIN
/* 40BE00-40BE08 00008 */
uchar CScore::CScore_ScalarDeletingDtor_thunk_n0x10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040be00 END

// !FUNC 0x0040e120 BEGIN
/* 40E120-40E1A8 00088 */
void CScore::CScore_dtor() { STUB_BODY(); }
// !FUNC 0x0040e120 END

// !FUNC 0x0040efd0 BEGIN
/* 40EFD0-40F064 00094 */
uint* CScore::Create() { STUB_BODY(); return 0; }
// !FUNC 0x0040efd0 END

// !FUNC 0x0040f070 BEGIN
/* 40F070-40F08E 0001E */
void* CScore::CScore_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040f070 END

// !FUNC 0x00411010 BEGIN
/* 411010-411B4B 00B3B */
uchar CScore::CScore_ctor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00411010 END

