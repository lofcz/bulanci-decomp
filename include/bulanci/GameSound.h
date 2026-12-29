#pragma once

#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CWeapon.h"

namespace GameSound {
    extern CDSReference<CDSAudioBank> effectsBank;

    int GetPan(const RECT* bounds);
    void PlayWeaponSound(CWeapon::Sound sampleIndex, CWeapon::Kind weaponKind, const RECT* bounds);

    inline CDSAudioPlayer* CreateCue(int sampleIndex) {
        return CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, NULL, sampleIndex);
    }
}
