#pragma once

#include <globals.h>

class CBulanek;
class CDsString;
struct DangerZoneNode;

namespace GameEvent {
    enum Message {
        SoundEnded = 1,
        SwitchPressed = 0xc8,
        ShowStartGame = 0xc9,
        ShowHistory = 0xca,
        ShowExit = 0xcb,
        ShowMenu = 0xcc,
        StartGame = 0xcd,
        RadioChanged = 0xce,
        OpenSession = 0xcf,
        SelectionChanged = 0xd0,
        ColorSelected = 0xd1,
        FirstPlayerKeys = 0xd2,
        SecondPlayerKeys = 0xd3,
        ThirdPlayerKeys = 0xd4,
        TextChanged = 0xd6,
        Hit = 0xd7,
        Kill = 0xd8,
        SyncWeapon = 0xd9,
        EditGameType = 0xda,
        HitQuip = 0xdb,
        PlayerName = 0xdd,
        PlayerColor = 0xde,
        Level = 0xdf,
        GameType = 0xe0,
        Chat = 0xe1,
        Countdown = 0xe2,
        Progress = 0xe3,
        FirstPage = 0xe5,
        PreviousPage = 0xe6,
        NextPage = 0xe7,
        LastPage = 0xe8,
        PauseState = 0xe9,
        Pause = 0xea,
        Resume = 0xeb,
        Setup = 0xec,
        ShowPauseDialog = 0xed,
        StartBonus = 0xee,
        EndBonus = 0xef,
        MovieStarted = 0xf0,
        MovieStopped = 0xf1,
        EnterZone = 0xf2,
        LeaveZone = 0xf3,
        RemoveExpiredShots = 0xf4,
        RemoveTeleportPoints = 0xf5,
        Respawn = 0xf6,
        ShowSplash = 0xf7,
        WeaponMode = 0xf8,
        Detach = 0xf9,
        BotBlocked = 0x102,
        Play = 0x80c8,
        PendingException = 0x80c9,
        ResumeGame = 0x80ca,
        Exit = 0x80cb,
        RoundComplete = 0x80cc,
        AbortRound = 0x80cd,
        SessionReady = 0x80ce
    };

    inline uint ColorData(uchar player, uchar color) {
        return (color << 8) + player;
    }

    inline uchar SelectedPlayer(uint data) { return static_cast<uchar>(data); }
    inline uchar SelectedColor(uint data) { return static_cast<uchar>(data >> 8); }

    inline uint BonusData(uchar bonus, uchar player) {
        return (bonus << 8) + player;
    }

    inline uchar BonusPlayer(uint data) { return static_cast<uchar>(data); }
    inline uint BonusKind(uint data) { return data >> 8; }

    inline uint HitData(uchar attacker, uchar flags) {
        return (attacker << 8) + flags;
    }

    inline uchar HitAttacker(uint data) { return static_cast<uchar>(data >> 8); }
    inline uchar HitFlags(uint data) { return static_cast<uchar>(data); }

    inline uint HitCreditData(int& credit) {
        return reinterpret_cast<uint>(&credit);
    }

    inline int& HitCredit(uint data) {
        return *reinterpret_cast<int*>(data);
    }

    inline uint ZoneData(DangerZoneNode* zone) {
        return reinterpret_cast<uint>(zone);
    }

    inline DangerZoneNode* Zone(uint data) {
        return reinterpret_cast<DangerZoneNode*>(data);
    }

    inline uint RespawnData(CBulanek* player) {
        return reinterpret_cast<uint>(player);
    }

    inline CBulanek* RespawnTarget(uint data) {
        return reinterpret_cast<CBulanek*>(data);
    }

    inline uint ChatData(const CDsString& text) {
        return reinterpret_cast<uint>(&text);
    }

    inline const CDsString& ChatText(uint data) {
        return *reinterpret_cast<const CDsString*>(data);
    }
}

namespace LevelEvent {
    enum {
        Describe, Initialize, Shutdown, ImageNotify, Hit, HitSuccess,
        Timer, EnterZone, LeaveZone, Receive, Start
    };
}

namespace GameSlot {
    enum {
        PlayerCount = 4,
        LastPlayer = PlayerCount - 1,
        Vampire = 32,
        Opponent = 36,
        Pickup = 100,
        PickupCount = 8,
        Bot = 125,
        Count = 128,
        BotCount = Count - Bot,
        None = 0xff
    };
}

namespace GameDirection {
    enum { Left, Right, Up, Down, Count, Mask = Count - 1 };
}

namespace GameAction {
    enum { Fire = GameDirection::Count, NextWeapon, Count };
}

namespace PlayerState {
    enum { Move = 0, Stop = GameDirection::Count, Face = Stop + GameDirection::Count };
}

namespace GameLayer {
    enum { Background, ByDepth, Foreground, Current = 0xff };
}

namespace GameArea {
    enum { Width = 800, Height = 515, Right = Width - 1, Bottom = Height };
}

namespace GameBonus {
    enum { Invisibility, Invulnerability, UnlimitedAmmo, Time, Count };
}
