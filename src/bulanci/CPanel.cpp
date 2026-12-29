#include "CPanel.h"
#include "CGame.h"
#include "CNumCounter.h"
#include "CStaticText.h"
#include "CDSBitmap.h"

// !FUNC 0x004280f0 BEGIN
/* 4280F0-428869 00779 */
CPanel::CPanel(CGame*) { STUB_BODY(); }
// !FUNC 0x004280f0 END

// !FUNC 0x004276c0 BEGIN
/* 4276C0-42770F 0004F */
void CPanel::UpdatePlayerScore(uchar slot, bool animate) {
    if (slot < 4) {
        scores[slot]->SetValue(game->GetPlayerScoreForMode(slot), animate);
        if (game->HasReachedDeathLimit(slot) && eliminatedIndicators[slot])
            eliminatedIndicators[slot]->Show();
    }
}
// !FUNC 0x004276c0 END

// !FUNC 0x00427710 BEGIN
/* 427710-42773B 0002B */
void CPanel::SetRoundTimerText(const CDsString& text) {
    timerLabel->SetLabel(text);
}
// !FUNC 0x00427710 END

// !FUNC 0x00427c90 BEGIN
/* 427C90-427D31 000A1 */
void CPanel::UpdatePlayerAmmoStrip(CBulanek*) { STUB_BODY(); }
// !FUNC 0x00427c90 END

// !FUNC 0x00426ce0 BEGIN
/* 426CE0-426D70 00090 */
void CPanel::CPanel_OnEvent(short param_1) { STUB_BODY(); }
// !FUNC 0x00426ce0 END

// !FUNC 0x00427510 BEGIN
/* 427510-42758A 0007A */
CPanel::CPanel() {}
// !FUNC 0x00427510 END

// !FUNC 0x00427590 BEGIN
/* 427590-427596 00006 */
uchar* CPanel::CPanel_GetTypeDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b3a08);
}
// !FUNC 0x00427590 END

// !FUNC 0x004275a0 BEGIN
/* 4275A0-4275A8 00008 */
uchar CPanel::CPanel_AdjustorThunk04_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004275a0 END

// !FUNC 0x004275b0 BEGIN
/* 4275B0-4275B8 00008 */
uchar CPanel::CPanel_AdjustorThunk10_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004275b0 END

// !FUNC 0x004275c0 BEGIN
/* 4275C0-4275C8 00008 */
uchar CPanel::CPanel_AdjustorThunk18_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004275c0 END

// !FUNC 0x004275d0 BEGIN
/* 4275D0-427632 00062 */
void CPanel::CPanel_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x004275d0 END

// !FUNC 0x00427640 BEGIN
/* 427640-4276B9 00079 */
void CPanel::CPanel_Render(char param_1) { STUB_BODY(); }
// !FUNC 0x00427640 END

// !FUNC 0x00427c10 BEGIN
/* 427C10-427C2E 0001E */
void* CPanel::CPanel_vDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00427c10 END

