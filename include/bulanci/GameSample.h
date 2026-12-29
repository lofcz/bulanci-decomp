#pragma once

namespace GameSample {
    enum Id {
        Switch = 0,
        Player1Spawn, Player1Hit, Player1Delayed,
        Player2Spawn, Player2Hit, Player2Delayed,
        Player3Spawn, Player3Hit, Player3Delayed,
        Player4Spawn, Player4Hit, Player4Delayed,
        ShotgunFire, RadioPress, ShotgunPickup, Reload, StartStop,
        Countdown, PistolEmpty, IconClick, PistolFire, ShotgunDeath, Death,
        History, Exit, Quit, StartGame, Play, Score, VolumePreview,
        TimeBonus, Invisibility, Ammo, OpponentBonus, Shield, Teleport,
        VampireSpawn = 38, VampireHit, VampireDelayed
    };
}
