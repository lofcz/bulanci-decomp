#include "CGame.h"
#include "CDSDirectPlay.h"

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
        struct HitMessage {
            uchar type, slot, owner, direction;
            short x, y;
        } message;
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

// !FUNC 0x00401d00 BEGIN
/* 401D00-401D21 00021 */
void* CGame::CGame_InitWidePathFromMbcs(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00401d00 END

// !FUNC 0x0040a840 BEGIN
/* 40A840-40A854 00014 */
uchar CGame::CGame_FocusLobbyScroller(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040a840 END

// !FUNC 0x004125b0 BEGIN
/* 4125B0-4125E1 00031 */
bool CGame::IsPlayerAliveForLastMan(uchar slot) const {
    if (round.gameType == 2 && slot < 4)
        return players[slot].lastManRound == round.lastManRound;
    return false;
}
// !FUNC 0x004125b0 END

// !FUNC 0x004128f0 BEGIN
/* 4128F0-41290E 0001E */
bool CGame::IsLocalPlayerSlot(uchar slot) const {
    return *players[slot].slotKey == config.defaults.key;
}
// !FUNC 0x004128f0 END

// !FUNC 0x00412720 BEGIN
/* 412720-41275A 0003A */
void CGame::CGame_InitPlayerSlotFromDefaults(int index) {
    slots[index].settings.field5 = config.defaults.field5;
    slots[index].settings.field6 = config.defaults.field6;
    slots[index].settings.profile = config.defaults.profile;
    slots[index].settings.key = config.defaults.key;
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
            config.field86 = 0;
            return;
        }
    }
}
// !FUNC 0x00412780 END

// !FUNC 0x00412800 BEGIN
/* 412800-41284F 0004F */
uchar CGame::CGame_OnSysMsg_DestroyPlayer(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00412800 END

// !FUNC 0x00412da0 BEGIN
/* 412DA0-412DF0 00050 */
void CGame::CGame_NetSendCountdown_t07(char param_1) { STUB_BODY(); }
// !FUNC 0x00412da0 END

// !FUNC 0x00412550 BEGIN
/* 412550-41258B 0003B */
uchar CGame::CGame_FindPlayerSlot(uchar player) {
    uchar slot = slotCount;
    uint key = *players[player].slotKey;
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
        if (static_cast<ScheduledEvent*>(events.entries[i])->key == key)
            return i;
    }
    return -1;
}
// !FUNC 0x00413120 END

// !FUNC 0x00413160 BEGIN
/* 413160-41317C 0001C */
uchar* CGame::CGame_GetControlBindingTable(uchar player) {
    return config.controlBindings[players[player].profile];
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
uchar CGame::CGame_NetSendOpposingEvent_t17(uint param_1, uint param_2, uint param_3) { STUB_BODY(); return 0; }
// !FUNC 0x004138b0 END

// !FUNC 0x00413b90 BEGIN
/* 413B90-413C41 000B1 */
void CGame::SendChat(uchar, const CDsString&, bool) { STUB_BODY(); }
// !FUNC 0x00413b90 END

// !FUNC 0x004144f0 BEGIN
/* 4144F0-414546 00056 */
uchar CGame::CGame_DeferTeamScoreSchedulerEvent(uchar param_1, uchar param_2, uint param_3, char param_4) { STUB_BODY(); return 0; }
// !FUNC 0x004144f0 END

// !FUNC 0x00414550 BEGIN
/* 414550-414638 000E8 */
uchar CGame::CGame_NetSendTeamScoreEvent_t16(uint param_1, uint param_2, uint param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00414550 END

// !FUNC 0x00414c60 BEGIN
/* 414C60-414C66 00006 */
uchar* CGame::CGame_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b3700);
}
// !FUNC 0x00414c60 END

// !FUNC 0x00414c70 BEGIN
/* 414C70-414C78 00008 */
uchar CGame::CGame_ScalarDeletingDtor_thunk_Sub1c(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00414c70 END

// !FUNC 0x00414c80 BEGIN
/* 414C80-414C88 00008 */
uchar CGame::CGame_ScalarDeletingDtor_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00414c80 END

// !FUNC 0x00414c90 BEGIN
/* 414C90-414C96 00006 */
uchar* CGame::CGame_GetTypeInfo_EventHandler() {
    return reinterpret_cast<uchar*>(&DAT_004b7c30);
}
// !FUNC 0x00414c90 END

// !FUNC 0x00414ca0 BEGIN
/* 414CA0-414DCC 0012C */
void CGame::CGame_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00414ca0 END

// !FUNC 0x00415220 BEGIN
/* 415220-415284 00064 */
uchar CGame::CGame_RebuildLevelListFromPlayerRecs(uint* param_1, int param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00415220 END

// !FUNC 0x00415290 BEGIN
/* 415290-415E11 00B81 */
uchar CGame::CGame_ProcessNetMessage(int param_1, int* param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00415290 END

// !FUNC 0x00415f60 BEGIN
/* 415F60-415F7E 0001E */
void* CGame::CGame_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00415f60 END


// !FUNC 0x00416407 BEGIN
/* 416407-416456 0004F */
uint CGame::Catch_00416407() { STUB_BODY(); return 0; }
// !FUNC 0x00416407 END

// !FUNC 0x004185a0 BEGIN
/* 4185A0-4185BF 0001F */
uchar CGame::CGame_OnNetMsg_t15_FireOnNetCustom(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004185a0 END

// !FUNC 0x0041a0c0 BEGIN
/* 41A0C0-41A0E8 00028 */
uchar CGame::CGame_DestroyObjectAtSlot(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041a0c0 END

// !FUNC 0x0041d280 BEGIN
/* 41D280-41D2BE 0003E */
uchar CGame::CGame_OnNetMsg_t18_PlaceWorldPickup(uint param_1, uint param_2, int* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0041d280 END

// !FUNC 0x0041d2c0 BEGIN
/* 41D2C0-41D2D1 00011 */
uchar CGame::CGame_OnNetMsg_t13_PlaceSpecialPickup(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041d2c0 END


// !FUNC 0x004209b0 BEGIN
/* 4209B0-4209EE 0003E */
uint CGame::CGame_DispatchPlayerAction(uchar param_1, uchar param_2, char param_3) { STUB_BODY(); return 0; }
// !FUNC 0x004209b0 END

// !FUNC 0x004209f0 BEGIN
/* 4209F0-420A64 00074 */
uchar CGame::CGaming_OnNetMsg_t0d_PlayerState(uchar param_1, uchar param_2, int* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x004209f0 END

// !FUNC 0x00428e20 BEGIN
/* 428E20-428E28 00008 */
uchar CGame::CDSChain_AdjustThisOffset_ThisMinus18(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00428e20 END

// !FUNC 0x0042eff0 BEGIN
/* 42EFF0-42F055 00065 */
uchar CGame::BroadcastEvent(ushort param_1, uint param_2, uint param_3, void* param_4) { STUB_BODY(); return 0; }
// !FUNC 0x0042eff0 END

// !FUNC 0x0043ca40 BEGIN
/* 43CA40-43CA48 00008 */
uchar CGame::CDSObject_ReleaseViaVtable_ThisMinus1c(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043ca40 END

// !FUNC 0x00413030 BEGIN
/* 413030-4130DD 000AD */
short CGame::CMenu_DoModalChild(void* param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00413030 END

// !FUNC 0x00413ce0 BEGIN
/* 413CE0-41408A 003AA */
void CGame::CGame_StartGame() { STUB_BODY(); }
// !FUNC 0x00413ce0 END

// !FUNC 0x00414170 BEGIN
/* 414170-414232 000C2 */
uchar CGame::CMenu_PickSession(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00414170 END

// !FUNC 0x00414280 BEGIN
/* 414280-414331 000B1 */
void CGame::CGame_GetOrCreateLevelScore() { STUB_BODY(); }
// !FUNC 0x00414280 END

// !FUNC 0x00414790 BEGIN
/* 414790-414847 000B7 */
void CGame::CMenu_ShowLobby(uchar param_1) { STUB_BODY(); }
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

