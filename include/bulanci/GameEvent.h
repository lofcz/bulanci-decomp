#pragma once

#include "IDSEventHandler.h"
#include <limits.h>

class CBulanek;
class CDsString;
struct TraceArea;

namespace GameBonus {
    enum Kind : uchar { Invisibility, Invulnerability, UnlimitedAmmo, Time, Count };
}

namespace GameEvent {
    enum HostStatus : uchar { StartEnabled = 1 };
    enum { FirstGameMessage = 200 };
    enum Message {
        SwitchPressed = FirstGameMessage,
        ShowStartGame,
        ShowHistory,
        ShowExit,
        ShowMenu,
        StartGame,
        RadioChanged,
        OpenSession,
        SelectionChanged,
        ColorSelected,
        FirstPlayerKeys,
        SecondPlayerKeys,
        ThirdPlayerKeys,
        TextChanged = 214,
        Hit,
        Kill,
        WeaponEmpty,
        EditGameType,
        AttackerQuip,
        PlayerName = 221,
        PlayerColor,
        Level,
        GameType,
        Chat,
        Countdown,
        HostStatusChanged,
        FirstPage = 229,
        PreviousPage,
        NextPage,
        LastPage,
        PauseState,
        Pause,
        Resume,
        Setup,
        ShowPauseDialog,
        StartBonus,
        EndBonus,
        MovieStarted,
        MovieStopped,
        EnterZone,
        LeaveZone,
        RemoveExpiredShots,
        RemoveTeleportPoints,
        Respawn,
        ShowSplash,
        WeaponMode,
        Detach,
        BotBlocked = 258,
        Play = CDSEventRecord::CloseMask | FirstGameMessage,
        PendingException,
        ResumeGame,
        Exit,
        RoundComplete,
        AbortRound,
        SessionReady
    };

    inline uint PackBytes(uchar low, uchar high) {
        return (high << CHAR_BIT) + low;
    }

    inline uint ColorData(uchar player, uchar color) {
        return PackBytes(player, color);
    }

    inline uchar SelectedPlayer(uint data) {
        return LOBYTE(data);
    }
    inline uchar SelectedColor(uint data) {
        return HIBYTE(data);
    }

    inline uint BonusData(GameBonus::Kind bonus, uchar player) {
        return PackBytes(player, bonus);
    }

    inline uchar BonusPlayer(uint data) {
        return LOBYTE(data);
    }
    inline GameBonus::Kind BonusKind(uint data) {
        return static_cast<GameBonus::Kind>(HIBYTE(data));
    }

    inline uint HitData(uchar attacker, uchar flags) {
        return PackBytes(flags, attacker);
    }

    inline uchar HitAttacker(uint data) {
        return HIBYTE(data);
    }
    inline uchar HitFlags(uint data) {
        return LOBYTE(data);
    }

    inline uint HitCreditData(int& credit) {
        return reinterpret_cast<uint>(&credit);
    }

    inline int& HitCredit(uint data) {
        return *reinterpret_cast<int*>(data);
    }

    inline uint ZoneData(TraceArea* zone) {
        return reinterpret_cast<uint>(zone);
    }

    inline TraceArea* Zone(uint data) {
        return reinterpret_cast<TraceArea*>(data);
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

namespace ScriptLanguage {
    enum { Czech = 1, English = 2, Current = Czech };
}

namespace LevelEvent {
    enum {
        Describe, Initialize, Shutdown, ImageNotify, Hit, HitSuccess,
        Timer, EnterZone, LeaveZone, Receive, Start
    };
}

namespace GameSlot {
    enum {
        FirstPlayer = 0,
        PlayerCount = 4,
        LastPlayer = PlayerCount - 1,
        Vampire = 32,
        Opponent = Vampire + PlayerCount,
        OpponentEnd = Opponent + PlayerCount,
        ShotgunPickup = 100,
        PickupCount = 8,
        PickupEnd = ShotgunPickup + PickupCount,
        Bot = 125,
        Count = 128,
        BotCount = Count - Bot,
        None = 0xff
    };

    inline bool IsPlayer(uchar slot) {
        return slot < PlayerCount;
    }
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
    enum Type : uchar { Background, ByDepth, Foreground, Current = 0xff };
}

namespace GameArea {
    enum { Width = 800, Height = 515, Right = Width - 1, Bottom = Height };
}
