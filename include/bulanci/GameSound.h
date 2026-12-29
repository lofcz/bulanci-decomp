#pragma once

#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CWeapon.h"

namespace GameSound {
    enum Channel { EffectsChannel = 1, MusicChannel = 2 };
    extern CDSReference<CDSAudioBank> effectsBank;

    CDSAudioPlayer* CreatePlayer(uint channel, IDSAudioSource* source, int pan, IDSEventHandler* receiver,
                                 bool preload);
    CDSAudioPlayer* TriggerBankSample(
        uint channel, CDSAudioBank* bank, int sampleIndex, int pan = DSBPAN_CENTER,
        IDSEventHandler* receiver = NULL, bool preload = true);
    void SetBalance(int balance);
    int GetPan(const RECT* bounds);
    void PlayWeaponSound(CWeapon::Sound sampleIndex, CWeapon::Kind weaponKind, const RECT* bounds);

    inline CDSAudioPlayer* CreateCue(int sampleIndex) {
        return TriggerBankSample(EffectsChannel, NULL, sampleIndex);
    }
}
