#pragma once

#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"

extern CDSReference<CDSAudioBank> effectsBank;

namespace GameSound {
    int GetPan(const RECT* bounds);
    void PlayWeaponSound(int sampleIndex, uchar weaponKind, const RECT* bounds);

    inline CDSAudioPlayer* CreateCue(int sampleIndex) {
        return CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, NULL, sampleIndex);
    }
}
