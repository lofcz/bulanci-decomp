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
#include "CDSStaticTexts.h"
#include "CGaming.h"
#include "IDSStream.h"
#include "_Globals.h"
#include <string.h>

const GUID DAT_00481a50 = {0x739ecd1d, 0x7ddc, 0x4116, {0x84, 0x44, 0x38, 0xf6, 0x77, 0xcb, 0x32, 0x9f}};
static const uchar maxAmmoForKind[6] = {5, 4, 4, 1, 4, 2};

unsigned int DAT_004aeb20[256] = {
    0x00000000, 0x000000ab, 0x0000ab00, 0x0000abab, 0x00ab0000, 0x00ab00ab, 0x00ab5700, 0x00ababab,
    0x00575757, 0x005757ff, 0x0057ff57, 0x0057ffff, 0x00ff5757, 0x00ff57ff, 0x00ffff57, 0x00ffffff,
    0x00efefef, 0x00dfdfdf, 0x00d3d3d3, 0x00c3c3c3, 0x00b7b7b7, 0x00ababab, 0x009b9b9b, 0x008f8f8f,
    0x007f7f7f, 0x00737373, 0x00676767, 0x00575757, 0x004b4b4b, 0x003b3b3b, 0x002f2f2f, 0x00232323,
    0x00ff0000, 0x00ef0000, 0x00e30000, 0x00d70000, 0x00cb0000, 0x00bf0000, 0x00b30000, 0x00a70000,
    0x009b0000, 0x008b0000, 0x007f0000, 0x00730000, 0x00670000, 0x005b0000, 0x004f0000, 0x00430000,
    0x00ffdbdb, 0x00ffbbbb, 0x00ff9f9f, 0x00ff7f7f, 0x00ff5f5f, 0x00ff4343, 0x00ff2323, 0x00ff0000,
    0x00ffab5f, 0x00ff9b43, 0x00ff8b23, 0x00ff7b00, 0x00e76f00, 0x00cf6300, 0x00b75700, 0x009f4f00,
    0x00ffffdb, 0x00fbfbb3, 0x00fbf787, 0x00f7f363, 0x00f7ef3b, 0x00efe733, 0x00ebdf2b, 0x00e3d727,
    0x00dbcb1f, 0x00d3c31b, 0x00cbb713, 0x00c3af0f, 0x00bba70b, 0x00b39b07, 0x00ab9300, 0x00a38b00,
    0x00d3ff5f, 0x00c7ff43, 0x00b7ff23, 0x00a3ff00, 0x0093e700, 0x0083cf00, 0x0077b700, 0x00639f00,
    0x00dbffdb, 0x00bfffbb, 0x009fff9f, 0x0083ff7f, 0x0063ff5f, 0x0043ff43, 0x0023ff23, 0x0000ff00,
    0x0000ff00, 0x0000ef00, 0x0000e300, 0x0000d700, 0x0007cb00, 0x0007bf00, 0x0007b300, 0x0007a700,
    0x00079b00, 0x00078b00, 0x00077f00, 0x00077300, 0x00076700, 0x00075b00, 0x00074f00, 0x00074300,
    0x00f3f3fb, 0x00e7e7f7, 0x00dfdff3, 0x00d7d7ef, 0x00cfcfeb, 0x00c7c7e7, 0x00bfbfe3, 0x00b7b7df,
    0x00afafdb, 0x00a7a7d7, 0x009f9fd3, 0x009797cf, 0x009393cb, 0x008b8bc7, 0x008383c3, 0x007b7bbf,
    0x007777bb, 0x006f6fb7, 0x006b6bb3, 0x006363af, 0x005f5fab, 0x005757a7, 0x005353a3, 0x004f4f9f,
    0x0047479b, 0x00434397, 0x003f3f93, 0x003b3b8f, 0x0033338b, 0x002f2f87, 0x002b2b83, 0x0027277f,
    0x0023237b, 0x00232377, 0x001f1f73, 0x001b1b6f, 0x0017176b, 0x00131367, 0x000f0f63, 0x000f0f5f,
    0x000b0b5b, 0x00070757, 0x00070757, 0x00070753, 0x0000004f, 0x0000004b, 0x00000047, 0x00000043,
    0x00ffdbc3, 0x00ffd3b3, 0x00ffcba7, 0x00ffc39b, 0x00ffbb8f, 0x00ffb37f, 0x00ffab73, 0x00ffa367,
    0x00ff9b57, 0x00ff934b, 0x00ff8b3f, 0x00ff8333, 0x00ff7b23, 0x00ff7317, 0x00ff6b0b, 0x00ff6300,
    0x00ffebe7, 0x00f7dfd7, 0x00efd3cb, 0x00e7c7bf, 0x00e3bbaf, 0x00dbb3a3, 0x00d3a797, 0x00cb9f8b,
    0x00c79783, 0x00bf8f77, 0x00b7876f, 0x00b37f63, 0x00ab775b, 0x00a36f53, 0x009b674b, 0x00976343,
    0x008f5f3f, 0x00875b3b, 0x00835737, 0x007b5333, 0x00734f2f, 0x006b4b2b, 0x00674b27, 0x005f4727,
    0x00574323, 0x00533b1f, 0x004b3b1b, 0x00433317, 0x003f2f17, 0x00372b13, 0x002f270f, 0x002b230f,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00ffffff,
};

uint DAT_004aef24[9] = {
    0x00088d00, 0x00cf5757, 0x009c7157, 0x00d73308, 0x00b3a900,
    0x00bb64bb, 0x007b7bc0, 0x005f5f5f, 0x00888888
};
const char* PTR_DAT_004aef78[3] = { "442", "232", "324" };

// !FUNC 0x0047ba70 BEGIN
ClassRegEntry gameClass(CGame::ClassId, &DAT_004b7bfc, CGame::CreateObject);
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
    return maxAmmoForKind[kind];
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
    if (slot < GameSlot::PlayerCount) {
        players[slot].deathCount = deaths;
        if (round.gameType == CBulanciConfigStore::DeathLimit && static_cast<int>(round.scoreLimits[CBulanciConfigStore::DeathLimit]) == deaths)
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
    Slot* local = 0;
    while (localSlot--) {
        if (slots[localSlot].playerId == config.playerId) {
            local = &slots[localSlot];
            break;
        }
    }
    for (int i = 0; i < GameSlot::PlayerCount; ++i)
        players[i].color = 0;
    int binding = FirstBindingIndex();
    for (int i = 0; i < config.localPlayerCount; ++i) {
        players[player].slot = local;
        players[player].name = config.bindings[binding].name;
        players[player].color = config.bindings[binding].color;
        players[player].profile = config.bindings[binding].profile;
        ++binding;
        ++player;
    }
    if (playerCount == 1) {
        round.gameType = CBulanciConfigStore::TimeLimit;
        round.scoreLimits[CBulanciConfigStore::TimeLimit] = 150;
        round.weaponMode = CBulanciConfigStore::AllWeapons;
    } else {
        round = config.round;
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
        config.localPlayerCount = config.lobby[CBulanciConfigStore::LocalCountIndex] + 1;
        config.playerId = 0;
        bufferingMessages = false;
        playerCount = 0;
        joinedPlayers = 0;
        slotCount = 0;
        for (int i = 0; i < GameSlot::PlayerCount; ++i) {
            slots[i].pauseState = 0;
            players[i].scoreBySlot[0] = 0;
            players[i].scoreBySlot[1] = 0;
            players[i].scoreBySlot[2] = 0;
            players[i].scoreBySlot[3] = 0;
        }
        if (!config.lobby[CBulanciConfigStore::JoinGame]) {
            playerCount = config.lobby[CBulanciConfigStore::PlayerCountIndex] + 1;
            config.firstLocalPlayer = 0;
            levelNames.Clear();
            int count = config.levels.size;
            for (int i = 0; i < count; ++i) {
                CBulanciConfigStore::Level* entry = config.LevelAt(i);
                levelNames.Add(entry->name, 0, true);
            }
            CGame_InitPlayerSlotFromDefaults(0);
            ++slotCount;
            seed = DAT_004b3bd8;
            if (config.localPlayerCount < playerCount) {
                network = new CDSDirectPlay;
                switch (config.lobby[CBulanciConfigStore::Provider]) {
                case CBulanciConfigStore::TcpIp: network->ConnectLobby(DPSPGUID_TCPIP, DAT_00481a50); break;
                case CBulanciConfigStore::Ipx: network->ConnectLobby(DPSPGUID_IPX, DAT_00481a50); break;
                default: CDSSimpleException::CDSSimpleException_Throw(4, 6);
                }
                // The original uses the ANSI DirectPlay interface with the wide name buffer.
                network->HostSession(reinterpret_cast<const char*>(computer));
                sessionState = WaitingForPlayers;
                config.playerId = slots[0].playerId = network->LocalPlayerId();
                for (uchar i = 0; i < config.localPlayerCount; ++i)
                    players[i].slot = &slots[0];
                joinedPlayers = config.localPlayerCount;
                ShowConnectingDialog();
            }
        } else {
            config.firstLocalPlayer = 0xff;
            network = new CDSDirectPlay;
            switch (config.lobby[CBulanciConfigStore::Provider]) {
            case CBulanciConfigStore::TcpIp: {
                CDsString host;
                CTcpIpConfig dialog;
                DoModalChild(&dialog, false);
                dialog.CDSView::SaveViewData(&host);
                network->ConnectTCP(DPSPGUID_TCPIP, DAT_00481a50, reinterpret_cast<const char*>(host.c_str()), 0);
                break;
            }
            case CBulanciConfigStore::Ipx: network->ConnectLobby(DPSPGUID_IPX, DAT_00481a50); break;
            default: CDSSimpleException::CDSSimpleException_Throw(4, 6);
            }
            GUID instance;
            PickSession(instance);
            sessionState = Joining;
            network->JoinSession(instance);
            config.playerId = network->LocalPlayerId();
            uchar packet[sizeof(JoinMessage)];
            JoinMessage& message = *reinterpret_cast<JoinMessage*>(packet);
            message.type = NetJoin;
            message.playerCount = config.localPlayerCount;
            message.version = config.version;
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
        sessionState = Configuring;
        ShowLobby();
    } catch (CDSException*) {
        ResetForLobby();
        throw;
    }
}
// !FUNC 0x00414dd0 END

// !FUNC 0x00412680 BEGIN
/* 412680-4126D4 00054 */
int CGame::GetPlayerScoreForMode(uchar slot) const {
    switch (round.gameType) {
    case CBulanciConfigStore::ScoreLimit:
        return players[slot].score;
    case CBulanciConfigStore::TimeLimit:
        return players[slot].score - players[slot].deathCount;
    default:
        return round.scoreLimits[CBulanciConfigStore::DeathLimit] - players[slot].deathCount;
    }
}
// !FUNC 0x00412680 END

// !FUNC 0x004126e0 BEGIN
/* 4126E0-412711 00031 */
int CGame::GetPlayerScoreForRanking(uchar slot) const {
    int score = GetPlayerScoreForMode(slot);
    if (round.gameType == CBulanciConfigStore::DeathLimit && !score)
        score = players[slot].eliminationOrder - GameSlot::PlayerCount;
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
        uchar message[] = {NetFire, slot};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412b60 END

// !FUNC 0x00412df0 BEGIN
/* 412DF0-412E88 00098 */
void CGame::SendCustomScriptPayload(IDSStream* stream) {
    if (network) {
        ScriptMessage message;
        message.type = NetScript;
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
        message.type = NetColor;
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
        message.type = NetGameType;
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
    if (network && send && config.supportsWeaponMode) {
        OptionMessage message;
        message.type = NetGameOption;
        message.option = round.weaponMode;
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
    if (round.weaponMode != option) {
        round.weaponMode = option;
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
        message.type = NetRename;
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
        message.type = NetLevel;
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
            config.LevelAt(--i);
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
    return slots[slot].pauseState;
}
// !FUNC 0x00412590 END

// !FUNC 0x00412a40 BEGIN
/* 412A40-412A74 00034 */
void CGame::SendPickup(uchar slot, uchar kind) {
    if (network) {
        uchar message[] = {NetEquipWeapon, slot, kind};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412a40 END

// !FUNC 0x00412990 BEGIN
/* 412990-4129BC 0002C */
void CGame::SendSpecialPickup(uchar slot) {
    if (network) {
        uchar message[] = {NetSpecialPickup, slot};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412990 END

// !FUNC 0x00412a80 BEGIN
/* 412A80-412ABC 0003C */
void CGame::SendPickup(uchar slot, uchar kind, uchar itemSlot) {
    if (network) {
        uchar message[4];
        message[0] = NetPickup;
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
        message.type = NetRespawn;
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
    if (slots[localSlot].pauseState == status)
        return;
    slots[localSlot].pauseState = status;
    if (network) {
        uchar message[3];
        message[0] = NetMidGameStatus;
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
        message.type = NetSpecialPickupSpawn;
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
        message.type = NetPickupSpawn;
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
        message.type = NetInput;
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
        uchar message[] = {NetReload, slot};
        network->Send(0, message, sizeof(message), 1);
    }
}
// !FUNC 0x00412c40 END

// !FUNC 0x00412b90 BEGIN
/* 412B90-412BE5 00055 */
void CGame::SendPlayerHit(uchar slot, uchar owner, uchar direction, const CDSImage::Point* position) {
    if (network) {
        HitMessage message;
        message.type = NetHit;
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
    if (round.gameType == CBulanciConfigStore::DeathLimit && slot < GameSlot::PlayerCount)
        return players[slot].deathCount == static_cast<int>(round.scoreLimits[CBulanciConfigStore::DeathLimit]);
    return false;
}
// !FUNC 0x004125b0 END

// !FUNC 0x004128f0 BEGIN
/* 4128F0-41290E 0001E */
bool CGame::IsLocalPlayerSlot(uchar slot) const {
    return players[slot].slot->playerId == config.playerId;
}
// !FUNC 0x004128f0 END

// !FUNC 0x00412720 BEGIN
/* 412720-41275A 0003A */
void CGame::CGame_InitPlayerSlotFromDefaults(int index) {
    slots[index].firstLocalPlayer = config.firstLocalPlayer;
    slots[index].localPlayerCount = config.localPlayerCount;
    slots[index].version = config.version;
    slots[index].playerId = config.playerId;
}
// !FUNC 0x00412720 END

// !FUNC 0x00412760 BEGIN
/* 412760-412771 00011 */
uchar CGame::CGame_GetSlotProfileByte(uchar index) {
    return slots[index].version;
}
// !FUNC 0x00412760 END

// !FUNC 0x00412780 BEGIN
/* 412780-4127C2 00042 */
void CGame::PrepareLobbySlots() {
    if (playerCount == 1)
        round.weaponMode = CBulanciConfigStore::AllWeapons;
    for (uchar i = slotCount; i != 0; ) {
        if (CGame_GetSlotProfileByte(--i) < 11) {
            config.supportsWeaponMode = false;
            return;
        }
    }
}
// !FUNC 0x00412780 END

// !FUNC 0x00412800 BEGIN
/* 412800-41284F 0004F */
void CGame::OnPlayerDestroyed(uint playerId) {
    if (sessionState == Joining)
        return;
    for (uchar slot = 0; slot < slotCount; ++slot) {
        if (slots[slot].playerId == playerId)
            CDSSimpleException::CDSSimpleException_Throw(2000, 27);
    }
}
// !FUNC 0x00412800 END

// !FUNC 0x00412da0 BEGIN
/* 412DA0-412DF0 00050 */
void CGame::NotifyCountdown(bool send) {
    BroadcastEvent(226, countdownStep, 0, 0);
    if (network && send) {
        uchar message[] = {NetCountdown, countdownStep};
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
    uint key = players[player].slot->playerId;
    while (slot != 0) {
        --slot;
        if (slots[slot].playerId == key)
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
    if (sessionState != Playing)
        return;
    if (!remote && network) {
        uchar message[] = {NetOpposingScore, team, player};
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
        message.type = NetChat;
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
    if (sessionState != Playing)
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
        uchar message[] = {NetTeamScore, team, player};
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
    countdown = static_cast<ushort>(config.round.scoreLimits[CBulanciConfigStore::TimeLimit]);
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
/* 415290-415EE9 00C59 */
void CGame::CGame_ProcessNetMessage(uint sender, uchar* message, uint /* length */) {
    if (!sender) {
        struct SystemMessage {
            uint type, objectType, playerId;
        };
        const SystemMessage& event = *reinterpret_cast<const SystemMessage*>(message);
        switch (event.type) {
        case 5:
            OnPlayerDestroyed(event.playerId);
            break;
        case 0x31:
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, 0x88770136);
            break;
        case 0x101:
            CDSSimpleException::CDSSimpleException_Throw(2000, 27);
            break;
        }
        return;
    }

    switch (message[0]) {
    case NetJoin: {
        if (config.firstLocalPlayer)
            break;
        const JoinMessage& request = *reinterpret_cast<const JoinMessage*>(message);
        // Q14: The join count is read directly from the packet again when assigning slots.
        const uchar& requested = request.playerCount;
        uchar packet[0x4000];
        RosterHeader& reply = *reinterpret_cast<RosterHeader*>(packet);
        memset(&reply, 0, sizeof(reply));
        reply.type = NetRoster;
        reply.recipient = sender;
        if (joinedPlayers + requested <= playerCount) {
            CDsString shared[512];
            int count = 0;
            int remaining = request.levelCount;
            const char* source = request.levels;
            while (remaining--) {
                char path[37];
                path[36] = 0;
                memcpy(path, source, 36);
                CDsString name((CDsShortWideConversion(path)));
                const int available = levelNames.count;
                for (int i = 0; i < available; ++i) {
                    const CDsString& candidate = levelNames.entries[i];
                    if (!candidate.Compare(name)) {
                        shared[count++] = name;
                        break;
                    }
                }
                source += 36;
            }
            if (count) {
                RebuildLevelList(shared, count);
                Slot* slot = &slots[slotCount++];
                slot->firstLocalPlayer = joinedPlayers;
                slot->localPlayerCount = requested;
                slot->version = request.version;
                slot->playerId = sender;
                for (uchar i = 0; i < requested; ++i)
                    players[joinedPlayers++].slot = slot;
                for (uchar i = 0; i < joinedPlayers; ++i) {
                    reply.versions[i] = players[i].slot->version;
                    reply.playerIds[i] = players[i].slot->playerId;
                }
                uchar* destination = packet + sizeof(reply);
                for (int i = count; i--; ) {
                    memcpy(destination, CDsShortNarrowConversion(shared[i].c_str()).text, 36);
                    destination += 36;
                }
                reply.levelCount = count;
            } else {
                reply.playerIds[1] = 2;
            }
        } else if (sessionState == WaitingForPlayers) {
            reply.playerIds[1] = 1;
        }
        reply.count = joinedPlayers;
        reply.limit = playerCount;
        reply.seed = seed;
        network->Send(0, packet, sizeof(reply) + reply.levelCount * 36, 1);
        if (joinedPlayers == playerCount && sessionState == WaitingForPlayers)
            IDSEventHandler::PostEventIfPresent(modalChild, 0x100, 0x8002, 0, 0);
        break;
    }
    case NetRoster: {
        const RosterHeader& reply = *reinterpret_cast<const RosterHeader*>(message);
        if (sessionState == Joining) {
            if (reply.recipient != config.playerId)
                break;
            if (!reply.playerIds[0]) {
                switch (reply.playerIds[1]) {
                case 0: CDSSimpleException::CDSSimpleException_Throw(2001, 28); break;
                case 1: CDSSimpleException::CDSSimpleException_Throw(2001, 88); break;
                case 2: CDSSimpleException::CDSSimpleException_Throw(2001, 89); break;
                }
            }
            sessionState = WaitingForPlayers;
        } else if (!reply.playerIds[0]) {
            break;
        }
        seed = reply.seed;
        playerCount = reply.limit;
        joinedPlayers = reply.count;
        slotCount = 0;
        uint lastKey = 0;
        // A successful roster starts with a nonzero DirectPlay ID. Each change
        // of ID starts a new slot shared by that peer's local players.
        Slot* slot;
        for (uchar i = 0; i < joinedPlayers; ++i) {
            if (lastKey != reply.playerIds[i]) {
                slot = &slots[slotCount++];
                slot->firstLocalPlayer = i;
                slot->localPlayerCount = 0;
                lastKey = slot->playerId = reply.playerIds[i];
                slot->version = reply.versions[i];
                if (lastKey == config.playerId)
                    config.firstLocalPlayer = i;
            }
            players[i].slot = slot;
            ++slot->localPlayerCount;
        }
        CDsString shared[512];
        const uchar* source = message + sizeof(reply);
        for (int i = 0; i < reply.levelCount; ++i) {
            char path[37];
            path[36] = 0;
            memcpy(path, source, 36);
            shared[i].Assign(CDsShortWideConversion(path));
            source += 36;
        }
        RebuildLevelList(shared, reply.levelCount);
        if (joinedPlayers == playerCount) {
            IDSEventHandler::PostEventIfPresent(modalChild, 0x100, 0x8002, 0, 0);
            if (!(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
                Scheduler_SuspendSlot(0);
        }
        break;
    }
    case NetColor: {
        const ColorMessage& color = *reinterpret_cast<const ColorMessage*>(message);
        players[color.player].color = color.color;
        NotifyPlayerColor(color.player, 0, false);
        break;
    }
    case NetRename: {
        const RenameMessage& rename = *reinterpret_cast<const RenameMessage*>(message);
        players[rename.player].name.Assign(rename.name);
        NotifyPlayerName(rename.player, 0, false);
        break;
    }
    case NetGameType: {
        const GameTypeMessage& settings = *reinterpret_cast<const GameTypeMessage*>(message);
        round.gameType = settings.gameType;
        round.scoreLimits[round.gameType] = settings.value;
        NotifyGameType(0, false);
        break;
    }
    case NetGameOption:
        round.weaponMode = message[1];
        NotifyGameOption(0, false);
        break;
    case NetLevel: {
        const LevelMessage& selected = *reinterpret_cast<const LevelMessage*>(message);
        level.Assign(CDsShortWideConversion(selected.level));
        selectedLevel = 0;
        NotifySelectedLevel(0, false);
        break;
    }
    case NetChat: {
        const ChatMessage& chat = *reinterpret_cast<const ChatMessage*>(message);
        CDsString text(chat.text);
        BroadcastEvent(225, chat.color, reinterpret_cast<uint>(&text), 0);
        break;
    }
    case NetCountdown:
        countdownStep = message[1];
        NotifyCountdown(false);
        break;
    case NetReady: {
        slots[message[1]].state = message[2];
        CDSView* child = modalChild;
        if (child && AllSlotsHaveState(message[2]))
            child->PostEvent(0x100, 0x8002, 0, 0);
        break;
    }
    case NetProgress: {
        const RoundMessage& progress = *reinterpret_cast<const RoundMessage*>(message);
        BroadcastEvent(227, progress.state, progress.value, 0);
        break;
    }
    case NetEquipWeapon:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->EquipPlayerWeapon(message[1], message[2]);
        break;
    case NetInput:
        if (sessionState == Playing) {
            const PlayerStateMessage& input = *reinterpret_cast<const PlayerStateMessage*>(message);
            CDSImage::Point position(input.x, input.y);
            static_cast<CGaming*>(modalChild)->ReceivePlayerState(input.slot, input.state, position);
        }
        break;
    case NetFire:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->OnRemotePrimaryAction(message[1]);
        break;
    case NetHit:
        if (sessionState == Playing) {
            const HitMessage& hit = *reinterpret_cast<const HitMessage*>(message);
            CDSImage::Point position(hit.x, hit.y);
            static_cast<CGaming*>(modalChild)->ResolvePlayerHit(hit.slot, hit.owner, hit.direction, &position, false);
        }
        break;
    case NetRespawn:
        if (sessionState == Playing) {
            const PlayerStateMessage& spawn = *reinterpret_cast<const PlayerStateMessage*>(message);
            int position[2] = {spawn.x, spawn.y};
            static_cast<CGaming*>(modalChild)->OnRemoteRespawn(spawn.slot, spawn.state, position);
        }
        break;
    case NetReload:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->OnRemoteReload(message[1]);
        break;
    case NetPause:
        if (sessionState == Playing)
            DAT_004b3b8c->PostEvent(0x100, message[1] ? 0x80cc : 0x80cd, 0, 0);
        break;
    case NetTime:
        if (sessionState == Playing) {
            countdown = reinterpret_cast<const CountdownMessage*>(message)->seconds;
            static_cast<CGaming*>(modalChild)->ShowCountdown(countdown);
        }
        break;
    case NetSpecialPickupSpawn:
        if (sessionState == Playing) {
            const SpecialPickupSpawnMessage& spawn = *reinterpret_cast<const SpecialPickupSpawnMessage*>(message);
            CDSImage::Point position(spawn.x, spawn.y);
            static_cast<CGaming*>(modalChild)->PlaceSpecialPickup(position);
        }
        break;
    case NetSpecialPickup:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->OnRemoteSpecialPickup(message[1]);
        break;
    case NetPickupSpawn:
        if (sessionState == Playing) {
            const PickupSpawnMessage& spawn = *reinterpret_cast<const PickupSpawnMessage*>(message);
            CDSImage::Point position(spawn.x, spawn.y);
            static_cast<CGaming*>(modalChild)->PlaceWorldPickup(spawn.kind, spawn.slot, position);
        }
        break;
    case NetPickup:
        if (sessionState == Playing)
            static_cast<CGaming*>(modalChild)->OnRemotePickup(message[3], message[2], message[1]);
        break;
    case NetScript:
        if (sessionState == Playing && commStream) {
            const ScriptMessage& script = *reinterpret_cast<const ScriptMessage*>(message);
            commStream->SetSize(0);
            commStream->WriteBytes(script.payload, script.size);
            commStream->Seek(0, 0);
            static_cast<CGaming*>(modalChild)->ReceiveCustomScriptPayload(commStream);
        }
        break;
    case NetMidGameStatus:
        if (sessionState == Playing) {
            slots[message[1]].pauseState = message[2];
            BroadcastEvent(233, message[1], message[2], 0);
        }
        break;
    case NetTeamScore:
        SendTeamScoreEvent(message[1], message[2], true);
        break;
    case NetOpposingScore:
        SendOpposingEvent(message[1], message[2], true);
        break;
    }
}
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
                for (uchar action = 0; action < CBulanciConfigStore::ActionCount; ++action) {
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
                        uchar command = receiveBuffer.front();
                        if (command >= NetEquipWeapon && command <= NetPickup) {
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
                sessions->SetStatus(gameTexts[65]);
                break;
            case 0:
                sessions->SetStatus(gameTexts[64]);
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
    CMsgDialog dialog(gameTexts[63], 1);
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
            config.bindings[binding].name = players[first + i].name;
            config.bindings[binding].color = players[first + i].color;
            ++binding;
        }
        if (playerCount != 1)
            config.round.weaponMode = round.weaponMode;
        config.round.scoreLimits[round.gameType] = round.scoreLimits[round.gameType];
        config.round.gameType = round.gameType;
        config.levelName = level;
        for (int i = slotCount; i--; )
            slots[i].roundProgress = 0;
        for (int i = playerCount; i--; ) {
            players[i].score = 0;
            players[i].deathCount = 0;
            players[i].eliminationOrder = GameSlot::PlayerCount;
        }
        nextEliminationOrder = 0;
        if (!config.firstLocalPlayer && network) {
            RoundMessage message;
            message.type = NetProgress;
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
            sessionState = WaitingForLevel;
            if (network) {
                slots[localSlot].state = 2;
                uchar ready[] = {NetReady, localSlot, 2};
                network->Send(0, ready, sizeof(ready), 1);
                if (!AllSlotsHaveState(2))
                    ShowConnectingDialog();
            }
            AddObserver(&counter);
            observing = true;
            sessionState = CountingDown;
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
        } catch (CDSException*) {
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

        sessionState = Playing;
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
        } catch (CDSException*) {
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
    } catch (CDSException*) {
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
    } catch (CDSException*) {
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
        config.levelScores.Append(scores);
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
    CLevelScore* score = static_cast<CLevelScore*>(config.levelScores.GetFirst());
    while (score && entry->name.Compare(score->levelName))
        score = static_cast<CLevelScore*>(config.levelScores.GetNext(score));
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
    } catch (CDSException*) {
        if (observing)
            RemoveObserver(&lobby);
        throw;
    }
}
// !FUNC 0x00414790 END

// !FUNC 0x00412850 BEGIN
/* 412850-412894 00044 */
void CGame::CopyScoreBlockToSlot(uchar slot, uint score, const uint* scoreBySlot) {
    if (slot < GameSlot::PlayerCount) {
        players[slot].score = score;
        for (int i = 0; i < GameSlot::PlayerCount; ++i)
            players[slot].scoreBySlot[i] = scoreBySlot[i];
    }
}
// !FUNC 0x00412850 END

// !FUNC 0x00413510 BEGIN
/* 413510-41355D 0004D */
void CGame::ResetForLobby() {
    sessionState = Inactive;
    receiveCapacity = 0;
    receiveBuffer.clear();
    roundActive = false;
    config.supportsWeaponMode = true;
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
        uchar message[] = { NetPause, static_cast<uchar>(command == 0x80cc) };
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
        message.type = NetTime;
        message.seconds = seconds;
        network->Send(0, &message, sizeof(message), 1);
    }
}
// !FUNC 0x00412a00 END

