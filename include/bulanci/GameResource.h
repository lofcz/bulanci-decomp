#pragma once

#include <globals.h>

namespace GameResource {
    const uint None = ~0u;

    enum Sound {
        EffectsBank = 0x10003, DefaultSoundBank,
        DayMusic = 0x10149, NightMusic, PauseMusic
    };

    enum Menu {
        NightOverlay = 0x10139, SplashImage, MenuFrame, StartBackground,
        ExitBackground, HistoryBackground,
        HistoryImage = 0x10043, HistorySelectedImage,
        ExitImage = 0x1004b, ExitSelectedImage,
        StartImage = 0x10093, StartSelectedImage,
        SwitchHover = 0x100d4, SwitchIdle,
        CrosshairImage = 0x100ad, ButtonFont, DefaultFont, MenuFont,
        CursorDotC = 0x10109, CursorDotB, CursorDotA,
        ExitUpperAnimation = 0x10131, ExitLowerAnimation
    };

    enum Control {
        PaletteImage = 0x10013, ColorStripImage,
        PlayerBackdrop = 0x1001b, FramedPortrait, PortraitImage, ButtonHover,
        ButtonNormal, ButtonPressed,
        FirstHover = 0x10037, FirstNormal, FirstPressed, PreviousHover,
        PreviousNormal, PreviousPressed, NextHover, NextNormal,
        NextPressed, LastHover, LastNormal, LastPressed,
        VolumeLeftHover = 0x10071, VolumeLeft, VolumeLeftPressed,
        RadioUncheckedHover = 0x10077, RadioCheckedHover, RadioUnchecked, RadioChecked,
        RadioPressed,
        VolumeRightHover = 0x1007d, VolumeRight, VolumeRightPressed,
        HorizontalThumbHover = 0x10081, VerticalThumbHover, HorizontalThumb, VerticalThumb,
        HorizontalThumbPressed, VerticalThumbPressed, DownHover, LeftHover,
        RightHover, UpHover, DownArrow, LeftArrow,
        RightArrow, UpArrow, DownPressed, LeftPressed,
        RightPressed, UpPressed
    };

    enum Panel {
        EliminatedImage = 0x10016,
        DigitFrame = 0x10021, UnlitLight, ReadyLight, StartSignal,
        SpellIcons = 0x1004e,
        PistolRound = 0x1006c,
        PanelImage = 0x10075, DigitStrip,
        ReloadBarImage = 0x1007c,
        PortraitFrame = 0x10080,
        ShotgunShell = 0x100a0, RocketRound, MachineGunRound, MineRound,
        DetonatorImage = 0x100a5, AmmoBackgroundImage, RocketLauncherIcon, MachineGunIcon,
        ShotgunIcon, MineIcon, DetonatorIcon, PistolIcon
    };

    enum Score {
        HighScoreBoard = 0x10095, Stand1First, Stand2First, Stand2Second,
        Stand3First, Stand3Second, Stand3Third, Stand4First,
        Stand4Second, Stand4Third, Stand4Fourth,
        ScoreBackground = 0x100a4,
        FirstPlaceA = 0x100b4, FirstPlaceB, FirstPlaceC, FirstPlaceD,
        SecondPlaceA, SecondPlaceB, SecondPlaceC, SecondPlaceD,
        ThirdPlaceA, ThirdPlaceB, ThirdPlaceC, ThirdPlaceD,
        FourthPlaceA, FourthPlaceB, FourthPlaceC, FourthPlaceD,
        ScoreOverlay = 0x1012f
    };

    enum { TracksPerPlace = FirstPlaceD - FirstPlaceA + 1 };

    enum Actor {
        PlayerDown = 0x100c4, VampireDown, PlayerLeft, VampireLeft,
        PlayerRight, VampireRight, PlayerUp, VampireUp,
        BlastDown = 0x100cc, VampireBlastDown, BlastLeft, VampireBlastLeft,
        BlastRight, VampireBlastRight, BlastUp, VampireBlastUp,
        DeathDownDown = 0x10127, DeathDownUp, DeathLeftLeft, DeathLeftRight,
        DeathRightLeft, DeathRightRight, DeathUpDown, DeathUpUp,
        GhostSequence = 0x100da,
        TeleportSequence = 0x10130
    };

    enum Weapon {
        BuckshotDown = 0x10017, BuckshotLeft, BuckshotRight, BuckshotUp,
        RocketDown = 0x10031, RocketLeft, RocketRight, RocketUp,
        BurstDown = 0x1004f, BurstLeft, BurstRight, BurstUp,
        BulletDown = 0x1006d, BulletLeft, BulletRight, BulletUp,
        MineSequence = 0x100b1, ExplosionSequence, ShotgunPickup,
        PistolDown = 0x1010d, PistolLeft, PistolRight, PistolUp,
        ShotgunDown, ShotgunLeft, ShotgunRight, ShotgunUp,
        MineDown, MineLeft, MineRight, MineUp,
        DetonatorDown, DetonatorLeft, DetonatorRight, DetonatorUp,
        MachineGunDown, MachineGunLeft, MachineGunRight, MachineGunUp,
        RocketLauncherDown, RocketLauncherLeft, RocketLauncherRight, RocketLauncherUp
    };

    enum Level {
        RocketLauncherPickup = 0x100db, TimeBonus, AmmoBonus, MachineGunPickup,
        MinePickup = 0x1010c,
        InvisibilityBonus = 0x10125, ShieldBonus,
        VampireLevel = 0x10144
    };
}

#define GAME_DIRECTION_TRACKS(name) \
    GameResource::name##Left, GameResource::name##Right, GameResource::name##Up, GameResource::name##Down

#define GAME_PLACE_TRACKS(place) \
    GameResource::place##PlaceA, GameResource::place##PlaceB, \
    GameResource::place##PlaceC, GameResource::place##PlaceD
