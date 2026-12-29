#ifndef BULANCI_GAME_EVENT_H
#define BULANCI_GAME_EVENT_H

namespace GameEvent {
    enum Message {
        SoundEnded = 1,
        SwitchPressed = 0xc8,
        RadioChanged = 0xce,
        SelectionChanged = 0xd0,
        ColorSelected = 0xd1,
        TextChanged = 0xd6,
        Hit = 0xd7,
        Kill = 0xd8,
        SyncWeapon = 0xd9,
        HitQuip = 0xdb,
        PlayerName = 0xdd,
        PlayerColor = 0xde,
        Level = 0xdf,
        GameType = 0xe0,
        Chat = 0xe1,
        Countdown = 0xe2,
        Progress = 0xe3,
        PauseState = 0xe9,
        Pause = 0xea,
        Resume = 0xeb,
        Setup = 0xec,
        ShowPauseDialog = 0xed,
        StartBonus = 0xee,
        EndBonus = 0xef,
        EnterZone = 0xf2,
        LeaveZone = 0xf3,
        RemoveExpiredShots = 0xf4,
        RemoveTeleportPoints = 0xf5,
        Respawn = 0xf6,
        WeaponMode = 0xf8,
        Detach = 0xf9,
        BotBlocked = 0x102,
        PendingException = 0x80c9,
        RoundComplete = 0x80cc,
        AbortRound = 0x80cd
    };
}

namespace GameSlot {
    enum {
        PlayerCount = 4,
        Vampire = 32,
        Opponent = 36,
        Pickup = 100,
        PickupCount = 8,
        Bot = 125,
        Count = 128,
        None = 0xff
    };
}

namespace GameDirection {
    enum { Left, Right, Up, Down, Count };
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

#endif
