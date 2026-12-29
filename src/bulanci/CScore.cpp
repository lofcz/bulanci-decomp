#include "CScore.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b860 BEGIN
ClassRegEntry scoreClass(0x7ff, reinterpret_cast<ClassRegEntry*>(&DAT_004b335c), CScore::Create);
// !FUNC 0x0047b860 END

// !FUNC 0x0047e110 BEGIN
// Compiler-generated exit callback for scoreClass.
// !FUNC 0x0047e110 END

// !FUNC 0x0040abd0 BEGIN
/* 40ABD0-40ABDF 0000F */
int __cdecl CScore::ComparePlayers(const void* left, const void* right) {
    return static_cast<const RankedPlayer*>(right)->score - static_cast<const RankedPlayer*>(left)->score;
}
// !FUNC 0x0040abd0 END

// !FUNC 0x0040abe0 BEGIN
/* 40ABE0-40AC12 00032 */
bool CScore::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (!repeat && (key == 27 || key == 13)) {
        EndModal(0x8003);
        return true;
    }
    return CWindow::CDSView_OnKeyDown(key, repeat);
}
// !FUNC 0x0040abe0 END

// !FUNC 0x0040bdd0 BEGIN
/* 40BDD0-40BDD6 00006 */
char** CScore::GetObjectClassTable() {
    return reinterpret_cast<char**>(&scoreClass);
}
// !FUNC 0x0040bdd0 END

// !FUNC 0x0040bde0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040bde0 END

// !FUNC 0x0040bdf0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040bdf0 END

// !FUNC 0x0040be00 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040be00 END

// !FUNC 0x0040e120 BEGIN
/* 40E120-40E1A8 00088 */
CScore::~CScore() {
    audio.player->CDSAudioPlayer_Stop(1);
}
// !FUNC 0x0040e120 END

// !FUNC 0x0040efd0 BEGIN
/* 40EFD0-40F064 00094 */
void* __cdecl CScore::Create() {
    return new CScore;
}
// !FUNC 0x0040efd0 END

// !FUNC 0x0040f070 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040f070 END

// !FUNC 0x00411010 BEGIN
/* 411010-411B4B 00B3B */
CScore::CScore(CGame* game) { STUB_BODY(); }
// !FUNC 0x00411010 END

