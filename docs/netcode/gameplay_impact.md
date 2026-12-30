# From multiplayer packets to gameplay

[Packet layouts](net_protocol.md) describe the two retail builds. The addresses
below identify the 1.80 senders in [CGame.cpp](../../src/bulanci/CGame.cpp).
All commands enter through `CGame::ProcessNetworkMessage` at `0x415290`.
Most in-round commands call [CGaming](../../src/bulanci/CGaming.cpp) only while
the session is playing.

## Room and round setup

| Hex | Sender | Effect at the receiver |
| --- | --- | --- |
| `00` | `0x414dd0 OpenNetworkSession` | The host checks free slots and intersects the level lists. |
| `01` | `0x415290 ProcessNetworkMessage` | Accept or reject the join, assign contiguous slots to peers and install the shared level list and seed. |
| `02` | `0x4139b0 NotifyPlayerName` | Update the player name and refresh the lobby text. |
| `03` | `0x412c70 NotifyPlayerColor` | Change the appropriate lobby color control. |
| `04` | `0x412cd0 NotifyGameType` | Update the selected game type and its limit. |
| `05` | `0x414340 NotifySelectedLevel` | Select the shared level by GUID. |
| `06` | `0x413b90 SendChat` | Add text from the indicated slot to the chat. |
| `07` | `0x412da0 NotifyCountdown` | Advance the countdown shown before play. |
| `08` | `0x413ce0 StartGame` | Set one peer's ready state. Close the waiting dialog when all peers agree. |
| `09` | `0x413ce0 StartGame` | Host status 1 enables the client's Start button and wakes the prompt timer. |
| `64` | `0x412d40 NotifyWeaponMode` | Set basic or full weapon availability. |

## Movement, hits and pickups

| Hex | Sender | Receiver or effect |
| --- | --- | --- |
| `0a` | `0x4124a0 SetLocalPauseState` | Update the peer's paused flag and broadcast the pause change. |
| `0b` | `0x413180 EndRound` | Post completion or cancellation to the modal view. |
| `0c` | `0x412a40 SendWeaponSelection` | `0x41f210 EquipPlayerWeapon` |
| `0d` | `0x412b10 SendPlayerState` | `0x4209f0 ReceivePlayerState` |
| `0e` | `0x412b60 SendPlayerFire` | `0x420a70 OnRemotePrimaryAction` |
| `0f` | `0x412b90 SendPlayerHit` | `0x417e80 ResolvePlayerHit` |
| `10` | `0x412bf0 SendRespawn` | `0x420510 OnRemoteRespawn` |
| `11` | `0x412c40 SendReload` | `0x4180c0 OnRemoteReload` |
| `12` | `0x412a00 SendCountdown` | Set the remaining seconds and refresh the arena clock. |
| `13` | `0x412950 SendShotgunSpawn` | `0x41d2c0 PlaceShotgunPickup` |
| `14` | `0x412990 SendShotgunPickup` | `0x41f030 OnRemoteShotgunPickup` |
| `15` | `0x412df0 SendCustomScriptPayload` | `0x4185a0 ReceiveCustomScriptPayload` passes the registered stream to the level. |
| `16` | `0x414550 StartBonus` | Start the bonus with the remote flag set. |
| `17` | `0x4138b0 EndBonus` | End the bonus with the remote flag set. |
| `18` | `0x412ac0 SendPickupSpawn` | `0x41d280 PlaceWorldPickup` |
| `19` | `0x412a80 SendPickup` | `0x41f010 OnRemotePickup` |

For a move, the receiver applies the transmitted position before pressing the
direction. For a stop, it releases the direction before applying the position.
For a turn in place, it selects the facing track first. This order matters
because [CBulanek](../../src/bulanci/CBulanek.cpp) snaps the perpendicular
coordinate on stop.

A primary action uses the actor's current weapon. A later hit supplies the
victim, attacker, flags and impact position. `ResolvePlayerHit` corrects the
remote victim's position, delivers the hit and checks whether to credit the
attacker. The remote path suppresses retransmission. Respawning and reloading
are independent messages.

The shotgun has a dedicated pickup path. Other pickups have an item slot in
the arena. The spawn packet places the weapon kind before that slot, while the
collection packet places the item slot first. The receiver calls
`OnRemotePickup(player, kind, itemSlot)`.

## Offline verification

[network_replay.py](../../scripts/frida/network_replay.py) drives the retail
game and the separately linked executable with a local transport substitute.
It checks both rejection cases exercised by the replay, an accepted join,
the visible lobby and chat, movement, weapon actions, item placement and
collection, pause, hit and respawn. The pause case uses the game's network
timer and compares the stream cursor and record contents after each delivery.

The `--steel-works` case uses the supplied Noční směna script. An upward hit
on obstacle 10 by player 1 starts a two-second timer. The level fires from
(500, 440) and sends `15 03 00 01 03 01`. The probe feeds those bytes back
to the same arena with the client role selected for the receive callback.
The host and received shots each render at 12 positions, 40 pixels apart,
before leaving the screen. The test compares the projectile against the
background at every position and checks that the pixels clear.

[pause_dialog.py](../../scripts/frida/pause_dialog.py) exercises Escape and
the Continue button. Each run checks the exact timer owners and indices,
video players and active sound players collected for that pause. It compares
the rendered caption and buttons and verifies that the controls disappear
when play resumes.
