#include "GameSound.h"
#include "CBulanci.h"
#include "GameEvent.h"

CDSReference<CDSAudioBank> GameSound::effectsBank;

CDSAudioPlayer* GameSound::CreatePlayer(
    uint channel, IDSAudioSource* source, int pan, IDSEventHandler* receiver, bool preload) {
    uint bufferCaps = 0;
    if (pan != DSBPAN_CENTER || channel == EffectsChannel)
        bufferCaps |= DSBCAPS_CTRLPAN;
    if (preload)
        bufferCaps |= DSBCAPS_STATIC;
    CDSAudioPlayer* player = new CDSAudioPlayer;
    player->Init(source, bufferCaps, receiver, channel);
    if (pan != DSBPAN_CENTER)
        player->SetPan(pan);
    return player;
}

void GameSound::SetBalance(int balance) {
    const int attenuationStep = 50;
    int levels[2];
    levels[EffectsChannel - 1] = balance < 0 ? balance * attenuationStep : DSBVOLUME_MAX;
    levels[MusicChannel - 1] = balance > 0 ? balance * -attenuationStep : DSBVOLUME_MAX;
    CDSAudioPlayer::ApplyChannelVolumes(levels, _countof(levels));
}

CDSAudioPlayer* GameSound::TriggerBankSample(
    uint channel, CDSAudioBank* bank, int sampleIndex, int pan, IDSEventHandler* receiver, bool preload) {
    if (!bank)
        bank = CBulanci::GetApp()->GetDefaultSoundBank();
    return CreatePlayer(channel, bank->GetSample(sampleIndex), pan, receiver, preload);
}

void GameSound::PlayWeaponSound(CWeapon::Sound sampleIndex, CWeapon::Kind weaponKind, const RECT* bounds) {
    if (sampleIndex == CWeapon::Silent)
        return;
    CDSAudioBank* bank = NULL;
    if (weaponKind > CWeapon::Shotgun)
        bank = effectsBank;
    CDSAudioPlayer::PlayAndRelease(
        TriggerBankSample(EffectsChannel, bank, sampleIndex, GetPan(bounds)));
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
