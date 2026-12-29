#include "CDSAnim.h"

// !FUNC 0x004390d0 BEGIN
void IDSAnim::SetTimelineActive(uchar repeat) {
    PauseIfPlaying();
    playbackFlags &= 2;
    if (repeat)
        playbackFlags |= 2;
    playbackFlags |= 1;
    player.TM_Play(repeat);
}
// !FUNC 0x004390d0 END

// !FUNC 0x00439470 BEGIN
/* 439470-439508 00098 */
void* CDSAnim::DefaultCtor(void* param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00439470 END

// !FUNC 0x00439510 BEGIN
/* 439510-439516 00006 */
uchar* CDSAnim::GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b832c);
}
// !FUNC 0x00439510 END

// !FUNC 0x00439560 BEGIN
/* 439560-43960A 000AA */
void* CDSAnim::ParameterizedCtor(int param_1, int param_2, int* param_3, int param_4) { STUB_BODY(); return 0; }
// !FUNC 0x00439560 END

