#include "GameSound.h"
#include "GameEvent.h"
#include "CWeapon.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"

void GameSound::PlayWeaponSound(int sound, uchar kind, const RECT* bounds) {
    if (sound != CWeapon::Silent) {
        CDSAudioBank* bank = NULL;
        if (kind > CWeapon::Shotgun)
            bank = effectsBank;
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, bank, sound, GetPan(bounds), NULL, true), false);
    }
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
