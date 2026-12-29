#include "CSessionList.h"
#include "CSessionItem.h"
#include "CListViewer.h"
#include "CStartGame2.h"
#include "CGame.h"
#include "CDSApiException.h"
#include "CTcpIpConfig.h"
extern "C" __declspec(dllimport) BOOL __stdcall GetComputerNameW(wchar_t*, DWORD*);
#include "CGameView.h"
#include "CGameCounter.h"
#include "CDirectKeyb.h"
#include "CDSApp.h"
#include "CDSException.h"
#include "CMsgDialog.h"
#include "CDSSimpleException.h"
#include "CLevelScore.h"
#include "CDSDirectPlay.h"
#include "CDSDirectXException.h"
#include "CDSClassRegistry.h"
#include "CGaming.h"
#include "IDSStream.h"
#include "_Globals.h"
#include <string.h>

// !FUNC 0x0047ba70 BEGIN
ClassRegEntry gameClass(0x7e0, &DAT_004b7bfc, CGame::CreateObject);
// !FUNC 0x0047ba70 END

// !FUNC 0x0047e1c0 BEGIN
// VC8 generates the exit callback for gameClass.
// !FUNC 0x0047e1c0 END

// !FUNC 0x0047baa0 BEGIN
CDSInterfaceLink gameUpdated(&gameClass, &DAT_004b7c40,
    CastClassInterface<CGame, IDSUpdated>);
// !FUNC 0x0047baa0 END

// !FUNC 0x0047e1d0 BEGIN
// VC8 generates the exit callback for gameUpdated.
// !FUNC 0x0047e1d0 END

// !FUNC 0x0047bad0 BEGIN
CDSInterfaceLink gameSubject(&gameClass, &subjectInterface,
    CastClassInterface<CGame, IDSSubject>);
// !FUNC 0x0047bad0 END

// !FUNC 0x0047e1e0 BEGIN
// VC8 generates the exit callback for gameSubject.
// !FUNC 0x0047e1e0 END

// !FUNC 0x00412490 BEGIN
/* 412490-41249E 0000E */
uchar CGame::GetMaxAmmoForKind(uchar kind) const {
    return DAT_00481a60[kind];
}
// !FUNC 0x00412490 END

// !FUNC 0x00412660 BEGIN
/* 412660-41267D 0001D */
uchar CGame::GetModeAndScoreLimit(uint& limit) const {
    limit = round.scoreLimits[round.gameType];
    return round.gameType;
}
// !FUNC 0x00412660 END

// !FUNC 0x004128a0 BEGIN
/* 4128A0-4128E1 00041 */
void CGame::SetPlayerDeathCount(uchar slot, int deaths) {
    if (slot < 4) {
        players[slot].deathCount = deaths;
        if (round.gameType == 2 && static_cast<int>(round.scoreLimits[2]) == deaths)
            players[slot].eliminationOrder = nextEliminationOrder++;
    }
}
// !FUNC 0x004128a0 END

// !FUNC 0x004127d0 BEGIN
/* 4127D0-4127F4 00024 */
void CGame::ThrowPendingException() {
    CDSException* exception = pendingException;
    pendingException = 0;
    throw exception;
}
// !FUNC 0x004127d0 END

// !FUNC 0x00412640 BEGIN
/* 412640-412657 00017 */
uchar CGame::FirstBindingIndex() const {
    switch (config.localPlayerCount) {
    case 2: return 1;
    case 3: return 3;
    default: return 0;
    }
}
// !FUNC 0x00412640 END

// !FUNC 0x00413620 BEGIN
/* 413620-4137AA 0018A */
void CGame::LoadLocalPlayerBindings() {
    int player = config.firstLocalPlayer;
    localSlot = slotCount;
    SlotProfile* local = 0;
    while (localSlot--) {
        if (slots[localSlot].settings.key == config.localPlayerId) {
            local = &slots[localSlot].settings;
            break;
        }
    }
    for (int i = 0; i < 4; ++i)
        players[i].color = 0;
    int binding = FirstBindingIndex();
    for (int i = 0; i < config.localPlayerCount; ++i) {
        players[player].slot = local;
        players[player].name = config.bindings[binding].label;
        players[player].color = config.bindings[binding].primary;
        players[player].profile = config.bindings[binding].secondary;
        ++binding;
        ++player;
    }
    if (mode == 1) {
        round.gameType = 1;
        round.scoreLimits[1] = 150;
        round.field19D = 1;
    } else {
        memcpy(&round, &config.optionBlock, sizeof(round));
    }
    selectedLevel = 0;
    if (!level.Length() && levelNames.count > 0)
        level = levelNames.entries[0];
    for (int i = 0; i < slotCount; ++i)
        slots[i].state = 0;
}
// !FUNC 0x00413620 END

// !FUNC 0x00413390 BEGIN
/* 413390-41340D 0007D */
bool CGame::AppendKeyToInputBuffer(uchar key, bool pressed) {
    if (!roundActive)
        return false;
    if (modalChild && pressed && key >= 0x74 && key <= 0x77 && keyCount + 1 < sizeof(keySequence)) {
        keySequence[keyCount] = '1' + (key - 0x74);
        ++keyCount;
        if (Scheduler_IsSlotSuspended(6))
            Scheduler_ResumeSlot(6, -1);
        else
            Scheduler_SetEventLastFireMs(6, -1);
        return true;
    }
    return false;
}
// !FUNC 0x00413390 END

// !FUNC 0x00414640 BEGIN
/* 414640-4146AC 0006C */
void CGame::SyncLobbySettings() {
    uchar first = config.firstLocalPlayer;
    uchar end = first + config.localPlayerCount;
    for (uchar player = first; player < end; ++player) {
        NotifyPlayerColor(player, 0, true);
        NotifyPlayerName(player, 0, true);
    }
    if (!FirstLocalPlayer()) {
        NotifyGameType(0, true);
        NotifySelectedLevel(0, true);
        NotifyGameOption(0, true);
    }
}
// !FUNC 0x00414640 END

// !FUNC 0x00414dd0 BEGIN
/* 414DD0-41521F 0044F */
void CGame::OpenNetworkSession() {
    try {
        selectedLevel = 0;
        wchar_t computer[35];
        DWORD length = 35;
        if (!GetComputerNameW(computer, &length))
            CDSApiException::CDSApiException_ThrowFromGetLastError();
        _wcslwr(computer);
        config.localPlayerCount = config.options[2] + 1;
        config.localPlayerId = 0;
        bufferingMessages = false;
        mode = 0;
        joinedPlayers = 0;
        slotCount = 0;
        for (int i = 0; i < 4; ++i) {
            slots[i].midGameStatus = 0;
            players[i].scoreBySlot[0] = 0;
            players[i].scoreBySlot[1] = 0;
            players[i].scoreBySlot[2] = 0;
            players[i].scoreBySlot[3] = 0;
        }
        if (!config.options[0]) {
            mode = config.options[1] + 1;
            config.firstLocalPlayer = 0;
            levelNames.count = 0;
            int count = config.levels.size;
            for (int i = 0; i < count; ++i) {
                CBulanciConfigStore::Level* entry = static_cast<CBulanciConfigStore::Level*>(config.levels.entries[i]);
                levelNames.Add(entry->name, 0, true);
            }
            CGame_InitPlayerSlotFromDefaults(0);
            ++slotCount;
            seed = DAT_004b3bd8;
            if (config.localPlayerCount < mode) {
                network = new CDSDirectPlay;
                switch (config.options[3]) {
                case 0: network->ConnectLobby(DAT_00486d30, DAT_00481a50); break;
                case 1: network->ConnectLobby(DAT_00486d40, DAT_00481a50); break;
                default: CDSSimpleException::CDSSimpleException_Throw(4, 6);
                }
                // The original uses the ANSI DirectPlay interface with the wide name buffer.
                network->HostSession(reinterpret_cast<const char*>(computer));
                gameType = 2;
                config.localPlayerId = slots[0].settings.key = network->LocalPlayerId();
                for (uchar i = 0; i < config.localPlayerCount; ++i)
                    players[i].slot = &slots[0].settings;
                joinedPlayers = config.localPlayerCount;
                ShowConnectingDialog();
            }
        } else {
            config.firstLocalPlayer = 0xff;
            network = new CDSDirectPlay;
            switch (config.options[3]) {
            case 0: {
                CDsString host;
                CTcpIpConfig dialog;
                DoModalChild(&dialog, false);
                dialog.CDSView::SaveViewData(&host);
                network->ConnectTCP(DAT_00486d30, DAT_00481a50, reinterpret_cast<const char*>(host.c_str()), 0);
                break;
            }
            case 1: network->ConnectLobby(DAT_00486d40, DAT_00481a50); break;
            default: CDSSimpleException::CDSSimpleException_Throw(4, 6);
            }
            GUID instance;
            PickSession(instance);
            gameType = 1;
            network->JoinSession(instance);
            config.localPlayerId = network->LocalPlayerId();
            uchar packet[sizeof(JoinMessage)];
            JoinMessage& message = *reinterpret_cast<JoinMessage*>(packet);
            message.type = 0;
            message.playerCount = config.localPlayerCount;
            message.signature = config.signature;
            message.levelCount = config.levels.size;
            char* destination = message.levels;
            for (int i = config.levels.size; i--; ) {
                CBulanciConfigStore::Level* entry = static_cast<CBulanciConfigStore::Level*>(config.levels.entries[i]);
                memcpy(destination, CDsShortNarrowConversion(entry->name.c_str()).text, 36);
                destination += 36;
            }
            network->Send(0, &message, 42 + message.levelCount * 36, 1);
            ShowConnectingDialog();
        }
        if (network)
            bufferedMessages.CDSEasyMemStream_InitBackingBuffer(8192, 4096);
        LoadLocalPlayerBindings();
        gameType = 3;
        ShowLobby();
    } catch (...) {
        ResetForLobby();
        throw;
    }
}
// !FUNC 0x00414dd0 END

// !FUNC 0x00412680 BEGIN
/* 412680-4126D4 00054 */
int CGame::GetPlayerScoreForMode(uchar slot) const {
    switch (round.gameType) {
    case 0:
        return players[slot].score;
    case 1:
        return players[slot].score - players[slot].deathCount;
    default:
        return round.scoreLimits[2] - players[slot].deathCount;
    }
}
// !FUNC 0x00412680 END

// !FUNC 0x004126e0 BEGIN
/* 4126E0-412711 00031 */
int CGame::GetPlayerScoreForRanking(uchar slot) const {
    int score = GetPlayerScoreForMode(slot);
    if (round.gameType == 2 && !score)
        score = players[slot].eliminationOrder - 4;
    return score;
}
// !FUNC 0x004126e0 END

// !FUNC 0x00414250 BEGIN
/* 414250-41427B 0002B */
void CGame::SetCommStream(IDSStream* stream) {
    stream->AddRef();
    commStream.Reset(stream);
}
// !FUNC 0x00414250 END

// !FUNC 0x00412930 BEGIN
/* 412930-412942 00012 */
uchar CGame::GetPlayerColor(uchar slot) const {
    return players[slot].color;
}
// !FUNC 0x00412930 END

// !FUNC 0x00412910 BEGIN
/* 412910-412922 00012 */
const CDsString& CGame::GetPlayerName(uchar slot) const {
    return players[slot].name;
}
// !FUNC 0x00412910 END

// !FUNC 0x00412b60 BEGIN
/* 412B60-412B8C 0002C */
void CGame::SendPlayerFire(uchar slot) {
    if (network) {
        uchar message[] = {0x0e, slot};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412b60 END

// !FUNC 0x00412df0 BEGIN
/* 412DF0-412E88 00098 */
void CGame::SendCustomScriptPayload(IDSStream* stream) {
    if (network) {
        ScriptMessage message;
        message.type = 0x15;
        message.size = static_cast<ushort>(stream->GetSize());
        stream->Seek(0, 0);
        stream->ReadBytes(message.payload, message.size);
        network->Send(0, &message, 3 + message.size, 1);
    }
}
// !FUNC 0x00412df0 END

// !FUNC 0x00412c70 BEGIN
/* 412C70-412CCF 0005F */
void CGame::NotifyPlayerColor(uchar player, IDSEventHandler* except, bool send) {
    BroadcastEvent(222, player, 0, except);
    if (network && send) {
        ColorMessage message;
        message.type = 3;
        message.player = player;
        message.color = players[player].color;
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412c70 END

// !FUNC 0x00412cd0 BEGIN
/* 412CD0-412D31 00061 */
void CGame::NotifyGameType(IDSEventHandler* except, bool send) {
    BroadcastEvent(224, 0, 0, except);
    if (network && send) {
        GameTypeMessage message;
        message.type = 4;
        message.value = round.scoreLimits[round.gameType];
        message.gameType = round.gameType;
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412cd0 END

// !FUNC 0x00412d40 BEGIN
/* 412D40-412D96 00056 */
void CGame::NotifyGameOption(IDSEventHandler* except, bool send) {
    BroadcastEvent(248, 0, 0, except);
    if (network && send && config.committed) {
        OptionMessage message;
        message.type = 100;
        message.option = round.field19D;
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412d40 END

// !FUNC 0x00412e90 BEGIN
/* 412E90-412EC2 00032 */
void CGame::SetPlayerColor(uchar player, uchar color, IDSEventHandler* except) {
    if (players[player].color != color) {
        players[player].color = color;
        NotifyPlayerColor(player, except, true);
    }
}
// !FUNC 0x00412e90 END

// !FUNC 0x00412ed0 BEGIN
/* 412ED0-412F0D 0003D */
void CGame::SetGameType(uchar gameType, uint value, IDSEventHandler* except) {
    if (round.gameType != gameType || round.scoreLimits[gameType] != value) {
        round.gameType = gameType;
        round.scoreLimits[gameType] = value;
        NotifyGameType(except, true);
    }
}
// !FUNC 0x00412ed0 END

// !FUNC 0x00412f10 BEGIN
/* 412F10-412F31 00021 */
void CGame::SetGameOption(uchar option, IDSEventHandler* except) {
    if (round.field19D != option) {
        round.field19D = option;
        NotifyGameOption(except, true);
    }
}
// !FUNC 0x00412f10 END

// !FUNC 0x004139b0 BEGIN
/* 4139B0-413A74 000C4 */
void CGame::NotifyPlayerName(uchar player, IDSEventHandler* except, bool send) {
    BroadcastEvent(221, player, 0, except);
    if (network && send) {
        RenameMessage message;
        message.type = 2;
        message.player = player;
        const CDsString& name = players[player].name;
        int length = name.Length();
        const wchar_t* text = name.c_str();
        uint bytes = (length + 1) * sizeof(wchar_t);
        memcpy(message.name, text, bytes);
        network->Send(0, &message, 2 + bytes, 1);
    }
}
// !FUNC 0x004139b0 END

// !FUNC 0x00413a80 BEGIN
/* 413A80-413B16 00096 */
void CGame::SetPlayerName(uchar player, CDsString name, IDSEventHandler* except) {
    if (players[player].name.Compare(name)) {
        players[player].name = name;
        NotifyPlayerName(player, except, true);
    }
}
// !FUNC 0x00413a80 END

// !FUNC 0x00414340 BEGIN
/* 414340-41441F 000DF */
void CGame::NotifySelectedLevel(IDSEventHandler* except, bool send) {
    BroadcastEvent(223, 0, 0, except);
    if (network && send) {
        LevelMessage message;
        message.type = 5;
        message.SetLevel(CDsShortNarrowConversion(level.c_str()).text);
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00414340 END

// !FUNC 0x00414420 BEGIN
/* 414420-4144B2 00092 */
void CGame::SetSelectedLevel(CDsString name, IDSEventHandler* except) {
    if (level.Compare(name)) {
        level = name;
        selectedLevel = 0;
        NotifySelectedLevel(except, true);
    }
}
// !FUNC 0x00414420 END

// !FUNC 0x00413560 BEGIN
/* 413560-413611 000B1 */
CBulanciConfigStore::Level* CGame::FindResourceByName(CDsString name) {
    for (int i = config.levels.size; i; ) {
        CBulanciConfigStore::Level* entry =
            static_cast<CBulanciConfigStore::Level*>(config.levels.entries[--i]);
        if (!entry->name.Compare(name))
            return entry;
    }
    return 0;
}
// !FUNC 0x00413560 END

// !FUNC 0x00413b20 BEGIN
/* 413B20-413B8F 0006F */
CDSObject* CGame::GetResource(uint id) {
    if (id >= 100000) {
        if (!selectedLevel)
            selectedLevel = FindResourceByName(level);
        return selectedLevel->storage->GetResource(id, 0);
    }
    return static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(id, 0);
}
// !FUNC 0x00413b20 END

// !FUNC 0x00413200 BEGIN
/* 413200-413212 00012 */
CGame::ColorSeed CGame::CopyDefaultPaletteSeed(int team) {
    return ColorSeed(DAT_004aef24[team]);
}
// !FUNC 0x00413200 END

// !FUNC 0x00413220 BEGIN
/* 413220-413389 00169 */
void CGame::BuildPaletteLut(uint* palette, ColorSeed tint) {
    memcpy(palette, DAT_004aeb20, 256 * sizeof(uint));
    palette[127] = tint.value;
    for (int i = 0; i < 15; ++i) {
        reinterpret_cast<uchar*>(&palette[112 + i])[2] = static_cast<uchar>(tint.channels.red + (15 - i) * (255 - tint.channels.red) / 15);
        reinterpret_cast<uchar*>(&palette[112 + i])[1] = static_cast<uchar>(tint.channels.green + (15 - i) * (255 - tint.channels.green) / 15);
        reinterpret_cast<uchar*>(&palette[112 + i])[0] = static_cast<uchar>(tint.channels.blue + (15 - i) * (255 - tint.channels.blue) / 15);
    }
    for (int i = 0; i < 24; ++i) {
        reinterpret_cast<uchar*>(&palette[128 + i])[2] = static_cast<uchar>(tint.channels.red - (i + 1) * tint.channels.red / 24);
        reinterpret_cast<uchar*>(&palette[128 + i])[1] = static_cast<uchar>(tint.channels.green - (i + 1) * tint.channels.green / 24);
        reinterpret_cast<uchar*>(&palette[128 + i])[0] = static_cast<uchar>(tint.channels.blue - (i + 1) * tint.channels.blue / 24);
    }
}
// !FUNC 0x00413220 END

// !FUNC 0x00413c50 BEGIN
/* 413C50-413C6F 0001F */
void CGame::BuildTeamPaletteLut(uint* palette, int team) {
    BuildPaletteLut(palette, CopyDefaultPaletteSeed(team));
}
// !FUNC 0x00413c50 END

// !FUNC 0x00414a80 BEGIN
/* 414A80-414C51 001D1 */
CGame::CGame() {
    app = static_cast<CDSApp*>(DAT_004b3b88);
    pendingException = 0;
    network = 0;
    modalChild = 0;
    keyboard = 0;
    selectedLevel = 0;
    ResetForLobby();
    Scheduler_RegisterEventSlot(7, 1, 7);
    Scheduler_RegisterEventSlot(6, 400, 7);
    Scheduler_RegisterEventSlot(5, 60000, 7);
    Scheduler_RegisterEventSlot(0, 1, 7);
    Scheduler_RegisterEventSlot(1, 1000, 7);
    Scheduler_RegisterEventSlot(2, 1000, 7);
    Scheduler_RegisterEventSlot(3, 0, 7);
    Scheduler_RegisterEventSlot(4, 1000, 7);
}
// !FUNC 0x00414a80 END

// !FUNC 0x00415ef0 BEGIN
/* 415EF0-415F57 00067 */
void* CGame::CreateObject() {
    return new CGame;
}
// !FUNC 0x00415ef0 END

// !FUNC 0x00412590 BEGIN
/* 412590-4125A2 00012 */
uchar CGame::GetPlayerMidGameStatus(uchar slot) const {
    return slots[slot].midGameStatus;
}
// !FUNC 0x00412590 END

// !FUNC 0x00412a40 BEGIN
/* 412A40-412A74 00034 */
void CGame::SendPickup(uchar slot, uchar kind) {
    if (network) {
        uchar message[] = {0x0c, slot, kind};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412a40 END

// !FUNC 0x00412990 BEGIN
/* 412990-4129BC 0002C */
void CGame::SendSpecialPickup(uchar slot) {
    if (network) {
        uchar message[] = {0x14, slot};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412990 END

// !FUNC 0x00412a80 BEGIN
/* 412A80-412ABC 0003C */
void CGame::SendPickup(uchar slot, uchar kind, uchar itemSlot) {
    if (network) {
        uchar message[4];
        message[0] = 0x19;
        message[3] = slot;
        message[1] = itemSlot;
        message[2] = kind;
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412a80 END

// !FUNC 0x00412bf0 BEGIN
/* 412BF0-412C3D 0004D */
void CGame::SendRespawn(uchar slot, uchar direction, const CDSImage::Point* position) {
    if (network) {
        PlayerStateMessage message;
        message.type = 0x10;
        message.state = direction;
        message.slot = slot;
        message.x = static_cast<short>(position->x);
        message.y = static_cast<short>(position->y);
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412bf0 END

// !FUNC 0x004124a0 BEGIN
/* 4124A0-412511 00071 */
void CGame::SetLocalMidGameStatus(uchar status) {
    if (slots[localSlot].midGameStatus == status)
        return;
    slots[localSlot].midGameStatus = status;
    if (network) {
        uchar message[3];
        message[0] = 0x0a;
        message[1] = localSlot;
        message[2] = status;
        network->Send(0, message, sizeof(message), 1);
    }
    BroadcastEvent(0xe9, localSlot, status, 0);
}
// !FUNC 0x004124a0 END

// !FUNC 0x00412950 BEGIN
/* 412950-41298D 0003D */
void CGame::SendSpecialPickupSpawn(const RECT* bounds) {
    if (network) {
        SpecialPickupSpawnMessage message;
        message.type = 0x13;
        message.x = static_cast<short>(bounds->left);
        message.y = static_cast<short>(bounds->top);
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412950 END

// !FUNC 0x00412ac0 BEGIN
/* 412AC0-412B0D 0004D */
void CGame::SendPickupSpawn(uchar kind, uchar slot, const RECT* bounds) {
    if (network) {
        PickupSpawnMessage message;
        message.type = 0x18;
        message.kind = kind;
        message.slot = slot;
        message.x = static_cast<short>(bounds->left);
        message.y = static_cast<short>(bounds->top);
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412ac0 END

// !FUNC 0x00412b10 BEGIN
/* 412B10-412B5D 0004D */
void CGame::SendPlayerState(uchar slot, uchar state, const RECT* bounds) {
    if (network) {
        PlayerStateMessage message;
        message.type = 0x0d;
        message.slot = slot;
        message.state = state;
        message.x = static_cast<short>(bounds->left);
        message.y = static_cast<short>(bounds->top);
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412b10 END

// !FUNC 0x00412c40 BEGIN
/* 412C40-412C6C 0002C */
void CGame::SendReload(uchar slot) {
    if (network) {
        uchar message[] = {0x11, slot};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412c40 END

// !FUNC 0x00412b90 BEGIN
/* 412B90-412BE5 00055 */
void CGame::SendPlayerHit(uchar slot, uchar owner, uchar direction, const CDSImage::Point* position) {
    if (network) {
        HitMessage message;
        message.type = 0x0f;
        // Q14: the original packs the two hit attributes before the target slot.
        message.owner = owner;
        message.direction = direction;
        message.slot = slot;
        message.x = static_cast<short>(position->x);
        message.y = static_cast<short>(position->y);
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412b90 END

// !FUNC 0x004125b0 BEGIN
/* 4125B0-4125E1 00031 */
bool CGame::HasReachedDeathLimit(uchar slot) const {
    if (round.gameType == 2 && slot < 4)
        return players[slot].deathCount == static_cast<int>(round.scoreLimits[2]);
    return false;
}
// !FUNC 0x004125b0 END

// !FUNC 0x004128f0 BEGIN
/* 4128F0-41290E 0001E */
bool CGame::IsLocalPlayerSlot(uchar slot) const {
    return players[slot].slot->key == config.localPlayerId;
}
// !FUNC 0x004128f0 END

// !FUNC 0x00412720 BEGIN
/* 412720-41275A 0003A */
void CGame::CGame_InitPlayerSlotFromDefaults(int index) {
    slots[index].settings.firstPlayer = config.firstLocalPlayer;
    slots[index].settings.playerCount = config.localPlayerCount;
    slots[index].settings.profile = config.signature;
    slots[index].settings.key = config.localPlayerId;
}
// !FUNC 0x00412720 END

// !FUNC 0x00412760 BEGIN
/* 412760-412771 00011 */
uchar CGame::CGame_GetSlotProfileByte(uchar index) {
    return slots[index].settings.profile;
}
// !FUNC 0x00412760 END

// !FUNC 0x00412780 BEGIN
/* 412780-4127C2 00042 */
void CGame::PrepareLobbySlots() {
    if (mode == 1)
        round.field19D = 1;
    for (uchar i = slotCount; i != 0; ) {
        if (CGame_GetSlotProfileByte(--i) < 11) {
            config.committed = 0;
            return;
        }
    }
}
// !FUNC 0x00412780 END

// !FUNC 0x00412800 BEGIN
/* 412800-41284F 0004F */
void CGame::OnPlayerDestroyed(uint playerId) {
    if (gameType == 1)
        return;
    for (uchar slot = 0; slot < slotCount; ++slot) {
        if (slots[slot].settings.key == playerId)
            CDSSimpleException::CDSSimpleException_Throw(2000, 27);
    }
}
// !FUNC 0x00412800 END

// !FUNC 0x00412da0 BEGIN
/* 412DA0-412DF0 00050 */
void CGame::NotifyCountdown(bool send) {
    BroadcastEvent(226, countdownStep, 0, 0);
    if (network && send) {
        uchar message[] = {7, countdownStep};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412da0 END

// !FUNC 0x004125f0 BEGIN
/* 4125F0-412631 00041 */
bool CGame::AllSlotsHaveState(uchar state) const {
    bool mismatch = false;
    for (uchar slot = slotCount; slot--; ) {
        if (slots[slot].state != state) {
            mismatch = true;
            break;
        }
    }
    return !mismatch;
}
// !FUNC 0x004125f0 END

// !FUNC 0x00412550 BEGIN
/* 412550-41258B 0003B */
uchar CGame::CGame_FindPlayerSlot(uchar player) {
    uchar slot = slotCount;
    uint key = players[player].slot->key;
    while (slot != 0) {
        --slot;
        if (slots[slot].settings.key == key)
            return slot;
    }
    return 0;
}
// !FUNC 0x00412550 END

// !FUNC 0x00413120 BEGIN
/* 413120-41315C 0003C */
int CGame::CGame_FindScheduledEventIndexByKey(uchar high, uchar low) {
    uint key = (high << 8) + low;
    for (int i = events.size; i != 0; ) {
        --i;
        if (static_cast<ScheduledEvent*>(events.entries[i])->userData == key)
            return i;
    }
    return -1;
}
// !FUNC 0x00413120 END

// !FUNC 0x00413160 BEGIN
/* 413160-41317C 0001C */
uchar* CGame::CGame_GetControlBindingTable(uchar player) {
    return config.ProfileAt(players[player].profile)->keys;
}
// !FUNC 0x00413160 END

// !FUNC 0x00413840 BEGIN
/* 413840-413879 00039 */
bool CGame::CGame_RemoveScheduledEventByKey(uchar high, uchar low, uchar skipRemoval) {
    if (!skipRemoval) {
        int index = CGame_FindScheduledEventIndexByKey(high, low);
        if (index >= 0)
            events.RemoveRange(index, 1);
        else
            return false;
    }
    return true;
}
// !FUNC 0x00413840 END

// !FUNC 0x00413880 BEGIN
/* 413880-4138AB 0002B */
CGame::ScheduledEvent* CGame::CGame_FindScheduledEventByKey(uchar high, uchar low) {
    int index = CGame_FindScheduledEventIndexByKey(high, low);
    return index >= 0 ? static_cast<ScheduledEvent*>(events.entries[index]) : 0;
}
// !FUNC 0x00413880 END

// !FUNC 0x004138b0 BEGIN
/* 4138B0-41393F 0008F */
void CGame::SendOpposingEvent(uchar team, uchar player, bool remote) {
    if (team <= 2 && !CGame_RemoveScheduledEventByKey(team, player, remote))
        return;
    if (gameType != 6)
        return;
    if (!remote && network) {
        uchar message[] = {0x17, team, player};
        network->Send(0, message, sizeof(message), 1);
    }
    CDSView* view = modalChild;
    if (view && view->GetObjectClassTable()->id == 0x7ed)
        static_cast<CGaming*>(modalChild)->PostOpposingHudEvent(team, player, remote);
}
// !FUNC 0x004138b0 END

// !FUNC 0x00413b90 BEGIN
/* 413B90-413C41 000B1 */
void CGame::SendChat(uchar color, const CDsString& text, IDSEventHandler* exclude) {
    BroadcastEvent(225, color, reinterpret_cast<uint>(&text), exclude);
    if (network) {
        ChatMessage message;
        message.type = 6;
        message.color = color;
        int length = text.Length();
        const wchar_t* data = text.c_str();
        uint bytes = (length + 1) * sizeof(wchar_t);
        memcpy(message.text, data, bytes);
        network->Send(0, &message, 2 + bytes, 1);
    }
}
// !FUNC 0x00413b90 END

// !FUNC 0x004144f0 BEGIN
/* 4144F0-414546 00056 */
void CGame::DeferTeamScoreEvent(uchar team, uchar player, uint delayMs, bool remote) {
    if (!remote) {
        ScheduledEvent* event = Scheduler_RegisterEventSlot(-1, delayMs, EventSlot::TrackTime);
        uint index = event->index;
        Scheduler_GetEventSlot(index)->userData = (team << 8) + player;
        events.Insert(event, 0, true);
    }
}
// !FUNC 0x004144f0 END

// !FUNC 0x00414550 BEGIN
/* 414550-414638 000E8 */
void CGame::SendTeamScoreEvent(uchar team, uchar player, bool remote) {
    if (gameType != 6)
        return;
    if (team > 2) {
        if (team == 3) {
            if (player < 3)
                countdown += 15;
            else {
                int remaining = countdown - 15;
                countdown = static_cast<ushort>(remaining > 1 ? remaining : 1);
            }
        }
    } else {
        ScheduledEvent* event = CGame_FindScheduledEventByKey(team, player);
        if (event) {
            Scheduler_SetEventLastFireMs(event->index, -1);
            return;
        }
        DeferTeamScoreEvent(team, player, 20000, remote);
    }
    if (!remote && network) {
        uchar message[] = {0x16, team, player};
        network->Send(0, message, sizeof(message), 1);
    }
    if (modalChild && modalChild->GetObjectClassTable()->id == 0x7ed)
        static_cast<CGaming*>(modalChild)->PostTeamScoreHudEvent(team, player, remote);
}
// !FUNC 0x00414550 END

// !FUNC 0x00414c60 BEGIN
/* 414C60-414C66 00006 */
ClassRegEntry* CGame::GetObjectClassTable() {
    return &gameClass;
}
// !FUNC 0x00414c60 END

// !FUNC 0x00414c70 BEGIN
/* 414C70-414C78 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00414c70 END

// !FUNC 0x00414c80 BEGIN
/* 414C80-414C88 00008 */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00414c80 END

// !FUNC 0x00414ca0 BEGIN
/* 414CA0-414DCC 0012C */
CGame::~CGame() {
    TeardownNetworkSession();
}
// !FUNC 0x00414ca0 END

// !FUNC 0x00415220 BEGIN
/* 415220-415284 00064 */
void CGame::RebuildLevelList(const CDsString* names, int count) {
    levelNames.Clear();
    for (int i = 0; i < count; ++i)
        levelNames.Add(names[i], 0, true);
    selectedLevel = 0;
}
// !FUNC 0x00415220 END

// !FUNC 0x00412520 BEGIN
/* 412520-41254A 0002A */
void CGame::BeginMessageBuffering() {
    if (network)
        bufferedMessages.SetSize(0);
    bufferingMessages = true;
}
// !FUNC 0x00412520 END

// !FUNC 0x004129c0 BEGIN
/* 4129C0-4129F2 00032 */
void CGame::StartCountdown() {
    countdown = static_cast<ushort>(config.optionBlock.limits[1]);
    Scheduler_ResumeSlot(4, -1);
    static_cast<CGaming*>(modalChild)->ShowCountdown(countdown);
}
// !FUNC 0x004129c0 END

// !FUNC 0x00412fa0 BEGIN
/* 412FA0-413023 00083 */
void CGame::CollectPauseTimers(CDynPtrArray* entries) {
    if (!(Scheduler_GetEventSlot(4)->flags & EventSlot::Suspended))
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(4));
    if (!(Scheduler_GetEventSlot(7)->flags & EventSlot::Suspended))
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(7));
    for (int i = events.size; i; )
        PauseEntry::Append(entries, PauseEntry::Timer, events.entries[--i]);
}
// !FUNC 0x00412fa0 END

// !FUNC 0x00415f80 BEGIN
/* 415F80-416025 000A5 */
void CGame::DrainRecordedNetMessages() {
    bufferingMessages = false;
    if (network) {
        while (HasBufferedMessages()) {
            uint sender;
            uint length;
            bufferedMessages.ReadBytes(&sender, sizeof(sender));
            bufferedMessages.ReadBytes(&length, sizeof(length));
            bufferedMessages.ReadBytes(receiveBuffer.get(), length);
            CGame_ProcessNetMessage(sender, receiveBuffer.get(), length);
        }
        bufferedMessages.SetSize(0);
    }
}
// !FUNC 0x00415f80 END

// !FUNC 0x00415290 BEGIN
/* 415290-415E11 00B81 */
// Network dispatcher at 415290 is declared in CGame.h.
// !FUNC 0x00415290 END

// !FUNC 0x00415f60 BEGIN
/* 415F60-415F7E 0001E */
// Compiler-generated interface adjustment or deleting destructor.
// !FUNC 0x00415f60 END


// !FUNC 0x00416030 BEGIN
/* 416030-416474 00444 */
void CGame::OnTimer(uint index) {
    try {
        if (index == 7) {
            Scheduler_SetEventLastFireMs(index, -1);
            if (!roundActive)
                return;
            CGaming* arena = static_cast<CGaming*>(modalChild);
            if (!arena)
                return;
            keyboard->CDirectKeyb_PollKeyboard();
            uchar player = config.firstLocalPlayer;
            for (uchar remaining = config.localPlayerCount; remaining--; ++player) {
                uchar* keys = CGame_GetControlBindingTable(player);
                for (uchar action = 0; action < 6; ++action) {
                    switch (keyboard->CDirectKeyb_GetKeyEdge(keys[action])) {
                    case CDirectKeyb::Pressed:
                        arena->DispatchPlayerAction(player, action, true);
                        break;
                    case CDirectKeyb::Released:
                        arena->DispatchPlayerAction(player, action, false);
                        break;
                    }
                }
            }
            return;
        }

        switch (index) {
        case 0: {
            Scheduler_SetEventLastFireMs(0, -1);
            uint sender = 0;
            bool retry = true;
            while (retry) {
                uint length = receiveCapacity;
                HRESULT result = network->Receive(&sender, receiveBuffer.get(), &length);
                switch (result) {
                case 0x8877001e: // DPERR_BUFFERTOOSMALL
                    receiveBuffer.resize(length);
                    receiveCapacity = length;
                    break;
                case 0:
                    if (bufferingMessages && sender) {
                        uchar command = receiveBuffer.get()[0];
                        if (command >= 12 && command <= 25) {
                            bufferedMessages.WriteBytes(&sender, sizeof(sender));
                            bufferedMessages.WriteBytes(&length, sizeof(length));
                            bufferedMessages.WriteBytes(receiveBuffer.get(), length);
                            retry = false;
                            break;
                        }
                    }
                    CGame_ProcessNetMessage(sender, receiveBuffer.get(), length);
                    retry = false;
                    break;
                case 0x887700be: // DPERR_NOMESSAGES
                    retry = false;
                    break;
                default:
                    CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
                }
            }
            break;
        }
        case 1: {
            Scheduler_SetEventLastFireMs(1, -1);
            CSessionList* sessions = static_cast<CSessionList*>(modalChild);
            CSessionItem* selected = sessions->CSessionList_GetPick();
            GUID instance;
            if (selected)
                instance = selected->sessionGuid;
            sessions->ClearSessions();
            HRESULT result = network->EnumSessions(CSessionList::AppendEnumSession, sessions);
            switch (result) {
            case 0x8877015e: // DPERR_CONNECTING
                sessions->SetStatus(PTR_PTR_004afbbc[65]);
                break;
            case 0:
                sessions->SetStatus(PTR_PTR_004afbbc[64]);
                break;
            default:
                CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
            }
            if (!selected) {
                if (sessions->GetListBox()->Count())
                    sessions->GetListBox()->SetItemSelected(0, 1);
            } else {
                sessions->CSessionList_SelectBySessionGuid(instance);
            }
            break;
        }
        case 2:
            Scheduler_SetEventLastFireMs(2, -1);
            if (++countdownStep < 5)
                NotifyCountdown(true);
            else
                --countdownStep;
            break;
        case 4:
            static_cast<CGaming*>(modalChild)->ShowCountdown(countdown - 1);
            break;
        case 6:
            keySequence[keyCount] = 0;
            for (uchar team = 0; team < 3; ++team) {
                if (!strcmp(keySequence + 1, PTR_DAT_004aef78[team])) {
                    SendTeamScoreEvent(team, keySequence[0] - '1', false);
                    break;
                }
            }
            keyCount = 0;
            Scheduler_SuspendSlot(6);
            break;
        default: {
            uint data = Scheduler_GetEventSlot(index)->userData;
            uchar team = static_cast<uchar>(data >> 8);
            SendOpposingEvent(team, static_cast<uchar>(data), false);
            break;
        }
        }
    } catch (CDSException* error) {
        if (pendingException)
            error->ReleaseObject();
        else
            pendingException = error;
        IDSEventHandler::PostEventIfPresent(modalChild, 0x100, 0x80c9, 0, 0);
    }
}
// !FUNC 0x00416030 END





// !FUNC 0x0043ca40 BEGIN
/* 43CA40-43CA48 00008 */
// Compiler-generated adjustment from IDSSubject to CGame::ReleaseObject.
// !FUNC 0x0043ca40 END

// !FUNC 0x004137b0 BEGIN
/* 4137B0-413840 00090 */
void CGame::ShowConnectingDialog() {
    CMsgDialog dialog(PTR_PTR_004afbbc[63], 1);
    DoModalChild(&dialog, true);
}
// !FUNC 0x004137b0 END

// !FUNC 0x00413030 BEGIN
/* 413030-4130DE 000AE */
ushort CGame::DoModalChild(CDSView* child, bool processNetwork) {
    if (processNetwork && network)
        Scheduler_ResumeSlot(0, -1);
    modalChild = child;
    ushort result = child->CDSView_DoModal(app);
    modalChild = 0;
    if (processNetwork && !(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
        Scheduler_SuspendSlot(0);
    switch (result) {
    case 0x8004:
        CDSSimpleException::CDSSimpleException_Throw(20, 0);
        break;
    case 0x8003:
        CDSSimpleException::CDSSimpleException_Throw(4, 6);
        // Fall through if the exception handler returns.
    case 0x80c9:
        ThrowPendingException();
    }
    return result;
}
// !FUNC 0x00413030 END

// !FUNC 0x00413ce0 BEGIN
/* 413CE0-414170 00490 */
void CGame::CGame_StartGame() {
    try {
        selectedLevel = 0;
        keyCount = 0;
        int binding = FirstBindingIndex();
        int first = config.firstLocalPlayer;
        for (uchar i = 0; i < config.localPlayerCount; ++i) {
            config.bindings[binding].label = players[first + i].name;
            config.bindings[binding].primary = players[first + i].color;
            ++binding;
        }
        if (mode != 1)
            config.optionBlock.flags[1] = round.field19D;
        config.optionBlock.limits[round.gameType] = round.scoreLimits[round.gameType];
        config.optionBlock.flags[0] = round.gameType;
        config.configTail = level;
        for (int i = slotCount; i--; )
            slots[i].roundProgress = 0;
        for (int i = mode; i--; ) {
            players[i].score = 0;
            players[i].deathCount = 0;
            players[i].eliminationOrder = 4;
        }
        nextEliminationOrder = 0;
        if (!config.firstLocalPlayer && network) {
            RoundMessage message;
            message.type = 9;
            message.state = 1;
            message.value = 0;
            network->Send(0, &message, sizeof(message), 1);
        }

        CGaming arena(this);
        bool attached = false;
        bool observing = false;
        bool counting = false;
        CGameCounter counter(arena.GetPreface());
        try {
            keyboard = new CDirectKeyb;
            app->CDSView_AddChild(&counter, 0);
            attached = true;
            app->FrameBody();
            arena.LoadLevelMusic();
            gameType = 4;
            if (network) {
                slots[localSlot].state = 2;
                uchar ready[] = {8, localSlot, 2};
                network->Send(0, ready, sizeof(ready), 1);
                if (!AllSlotsHaveState(2))
                    ShowConnectingDialog();
            }
            AddObserver(&counter);
            observing = true;
            gameType = 5;
            countdownStep = 0xff;
            if (!config.firstLocalPlayer) {
                Scheduler_ResumeSlot(2, -1);
                counting = true;
            }
            DoModalChild(&counter, true);
            if (counting) {
                counting = false;
                Scheduler_SuspendSlot(2);
            }
            observing = false;
            RemoveObserver(&counter);
            attached = false;
            app->DetachChild(&counter);
        } catch (...) {
            if (counting)
                Scheduler_SuspendSlot(2);
            if (observing)
                RemoveObserver(&counter);
            if (attached)
                app->DetachChild(&counter);
            if (keyboard) {
                keyboard->ReleaseObject();
                keyboard = 0;
            }
            throw;
        }

        gameType = 6;
        roundActive = true;
        bool watchingArena = false;
        try {
            Scheduler_ResumeSlot(7, -1);
            AddObserver(&arena);
            watchingArena = true;
            DoModalChild(&arena, true);
            watchingArena = false;
            RemoveObserver(&arena);
            if (!(Scheduler_GetEventSlot(7)->flags & EventSlot::Suspended))
                Scheduler_SuspendSlot(7);
            keyboard->ReleaseObject();
            keyboard = 0;
        } catch (...) {
            if (!Scheduler_IsSlotSuspended(6))
                Scheduler_SuspendSlot(6);
            if (watchingArena)
                RemoveObserver(&arena);
            if (keyboard) {
                if (!Scheduler_IsSlotSuspended(7))
                    Scheduler_SuspendSlot(7);
                keyboard->ReleaseObject();
                keyboard = 0;
            }
            throw;
        }
        ResetForLobby();
    } catch (...) {
        ResetForLobby();
        throw;
    }
}
// !FUNC 0x00413ce0 END

// !FUNC 0x00414170 BEGIN
/* 414170-414249 000D9 */
void CGame::PickSession(GUID& session) {
    CSessionList dialog;
    Scheduler_ResumeSlot(1, -1);
    try {
        DoModalChild(&dialog, false);
        Scheduler_SuspendSlot(1);
    } catch (...) {
        Scheduler_SuspendSlot(1);
        throw;
    }
    CSessionItem* selected = dialog.CSessionList_GetPick();
    session = selected->sessionGuid;
}
// !FUNC 0x00414170 END

// !FUNC 0x00414280 BEGIN
/* 414280-414331 000B1 */
CScoreItem* CGame::CGame_GetOrCreateLevelScore() {
    CBulanciConfigStore::Level* entry = FindResourceByName(level);
    CLevelScore* scores = FindLevelScore();
    if (!scores) {
        scores = new CLevelScore;
        scores->levelName = entry->name;
        config.chain.Append(scores);
    }
    int deaths = players[0].deathCount;
    int kills = players[0].score;
    return scores->AddPlayerScore(GetPlayerName(0), kills, deaths);
}
// !FUNC 0x00414280 END

// !FUNC 0x00413940 BEGIN
/* 413940-4139A4 00064 */
CLevelScore* CGame::FindLevelScore() {
    CBulanciConfigStore::Level* entry = FindResourceByName(level);
    CLevelScore* score = static_cast<CLevelScore*>(config.chain.GetFirst());
    while (score && entry->name.Compare(score->levelName))
        score = static_cast<CLevelScore*>(config.chain.GetNext(score));
    return score;
}
// !FUNC 0x00413940 END

// !FUNC 0x00414790 BEGIN
/* 414790-414869 000D9 */
void CGame::ShowLobby() {
    PrepareLobbySlots();
    CStartGame2 lobby(this);
    bool observing = false;
    try {
        AddObserver(&lobby);
        observing = true;
        SyncLobbySettings();
        DoModalChild(&lobby, true);
        observing = false;
        RemoveObserver(&lobby);
    } catch (...) {
        if (observing)
            RemoveObserver(&lobby);
        throw;
    }
}
// !FUNC 0x00414790 END

// !FUNC 0x00412850 BEGIN
/* 412850-412894 00044 */
void CGame::CopyScoreBlockToSlot(uchar slot, uint score, const uint* scoreBySlot) {
    if (slot < 4) {
        players[slot].score = score;
        for (int i = 0; i < 4; ++i)
            players[slot].scoreBySlot[i] = scoreBySlot[i];
    }
}
// !FUNC 0x00412850 END

// !FUNC 0x00413510 BEGIN
/* 413510-41355D 0004D */
void CGame::ResetForLobby() {
    gameType = 0;
    receiveCapacity = 0;
    receiveBuffer.clear();
    roundActive = false;
    config.committed = 1;
    selectedLevel = 0;
    ClearSchedulerChildren();
    TeardownNetworkSession();
}
// !FUNC 0x00413510 END

// !FUNC 0x004130e0 BEGIN
/* 4130E0-41311C 0003C */
void CGame::ClearSchedulerChildren() {
    for (int i = events.size; i; ) {
        ScheduledEvent* event = static_cast<ScheduledEvent*>(events.entries[--i]);
        Scheduler_FreeSlotIfLive(event->index);
    }
    events.size = 0;
}
// !FUNC 0x004130e0 END

// !FUNC 0x00412460 BEGIN
/* 412460-412490 00030 */
void CGame::TeardownNetworkSession() {
    if (network) {
        network->ReleaseObject();
        network = 0;
    }
    bufferedMessages.Close();
}
// !FUNC 0x00412460 END

// !FUNC 0x00414770 BEGIN
/* 414770-414782 00012 */
// The implicit IDSSubject destructor releases the observer array.
// !FUNC 0x00414770 END

// !FUNC 0x00414910 BEGIN
/* 414910-41491F 0000F */
// Generated here from the inline CLevelNameList destructor.
// !FUNC 0x00414910 END

// !FUNC 0x00407e10 BEGIN
/* 407E10-407E1F 0000F */
// Generated here from the inline CDynPtrArray destructor.
// !FUNC 0x00407e10 END

// !FUNC 0x00413180 BEGIN
/* 413180-4131FA 0007A */
void CGame::EndRound(bool notify, ushort command) {
    for (uint i = 0; i < 8; ++i) {
        if (!(Scheduler_GetEventSlot(i)->flags & EventSlot::Suspended))
            Scheduler_SuspendSlot(i);
    }
    roundActive = false;
    app->ClearKeyBlocks();
    if (network && notify) {
        uchar message[] = { 0x0b, static_cast<uchar>(command == 0x80cc) };
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00413180 END

// !FUNC 0x00412a00 BEGIN
/* 412A00-412A33 00033 */
void CGame::SendCountdown(ushort seconds) {
    countdown = seconds;
    if (network) {
        CountdownMessage message;
        message.type = 0x12;
        message.seconds = seconds;
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412a00 END

