#include "GameSound.h"
#include "GameEvent.h"

CDSReference<CDSAudioBank> GameSound::effectsBank;

void GameSound::PlayWeaponSound(CWeapon::Sound sampleIndex, CWeapon::Kind weaponKind, const RECT* bounds) {
    if (sampleIndex == CWeapon::Silent)
        return;
    CDSAudioBank* bank = NULL;
    if (weaponKind > CWeapon::Shotgun)
        bank = effectsBank;
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, bank, sampleIndex, GetPan(bounds)));
}

int GameSound::GetPan(const RECT* bounds) {
    enum { MaxPan = 1500 };
    int center = (bounds->left + bounds->right) / 2;
    if (center > GameArea::Width)
        center = GameArea::Width;
    else if (center < 0)
        center = 0;
    return center * (MaxPan * 2) / GameArea::Width - MaxPan;
}
