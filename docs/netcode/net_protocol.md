# Bulánci multiplayer protocol

Versions 1.80 and 1.82 use the same packet layouts. [CGame.cpp](../../src/bulanci/CGame.cpp)
defines the packed messages and owns the session. [CGaming.cpp](../../src/bulanci/CGaming.cpp)
applies messages to the current arena. The [gameplay table](gameplay_impact.md) pairs senders
with their effects. Code addresses on these pages refer to 1.80.

## Transport

[CDSDirectPlay](../../src/bulanci/CDSDirectPlay.cpp) owns the DirectPlay connection
at `+0x04`, the lobby interface at `+0x08` and the local DirectPlay player ID at `+0x38`.
Each computer has one DirectPlay player ID, even when several people share the keyboard.
A game slot identifies an actor. A peer index identifies the computer that controls one
or more consecutive slots.

The embedded [CDSDirectPlaySender](../../src/bulanci/CDSDirectPlaySender.cpp)
occupies `0x50` bytes at `+0x3c` in the `0x8c`-byte connection object. Its bases are
`CDSObject` and `IDSRunnable`. The latter supplies the entry point for the worker.

| Address | Routine | Responsibility |
| --- | --- | --- |
| `0x43ae70` | `SetGuids` | Create the connection and lobby COM interfaces. |
| `0x43b360` | `ConnectTCP` | Build a compound address from the provider and host. |
| `0x43b620` | `ConnectLobby` | Enumerate connections for the selected provider. |
| `0x43ac00` | `EnumSessions` | Filter available sessions by application GUID. |
| `0x43af00` | `HostSession` | Open with protocol, keepalive and host migration flags (`0x2044`). |
| `0x43afa0` | `JoinSession` | Open the selected instance with the protocol flag. |
| `0x43aca0` | `CreateLocalPlayer` | Bind the sender to the new local player ID. |
| `0x43b6d0` | `Send` | Pass the payload and length to the sender. The recipient and flags are ignored. |
| `0x43b680` | `EnqueueSend` | Append a 32-bit length and payload while holding the queue lock, then signal the worker. |
| `0x43ad20` | `Run` | Read a record, release the lock and send the payload to `DPID_ALLPLAYERS` with `DPSEND_GUARANTEED`. |
| `0x43ab70` | `Receive` | Return the DirectPlay status, sender, payload and byte count. |

The queue length prefix stays inside the process. The first byte of a game packet
on the wire is the command. DirectPlay supplies the sender separately.

## Delivery and pause

`CGame::OnTimer` at `0x416030` runs through the `IDSUpdated` base at `CGame + 4`.
Timer zero polls one message. If the buffer is too small, the timer resizes it to
the requested length and retries. The connection, receive buffer and capacity
are at `CGame + 0x1dc`, `+0x1e0` and `+0x1e4`. Normal delivery calls
`CGame::ProcessNetworkMessage` at `0x415290`.

[DirectPlay system messages](../../include/bulanci/DirectPlay.h) have sender zero
and a 32-bit type. Player destruction (`0x05`) raises `PlayerLeft` for a known
peer outside the joining state. Session loss (`0x31`) raises `DPERR_SESSIONLOST`.
A host change (`0x101`) also raises `PlayerLeft`, even though the session flags
allow DirectPlay to migrate the host.

`CGaming::RunPauseDialog` calls `CGame::BeginMessageBuffering` at `0x412520`.
While the dialog is open, the timer writes commands `0x0c` through `0x19` into
the stream at `+0x1b0`. A record consists of a 32-bit sender, a 32-bit length
and the message bytes. System messages, pause changes and round termination
still take effect immediately.

`EndMessageBuffering` at `0x415f80` reads from the current cursor and then clears
the stream. The writes leave the cursor at the end. In the offline replay a movement
packet advances it to 15 and a round-time packet advances it to 26. The resume
packet leaves it at 26. Both retail builds clear the stream without dispatching
the movement or changing the clock from 98 to 97.

## Session and lobby

The seven values of `CGame::SessionState` in order are `Inactive`, `Joining`,
`WaitingForPlayers`, `Configuring`, `WaitingForLevel`, `CountingDown` and `Playing`.
The host starts with its installed GUIDs. Each accepted join intersects that
list with the incoming list. The host writes the shared GUIDs into its reply in
reverse order. The receiver reconstructs peers from consecutive runs of the
same owner ID.

All sizes below include the command byte. Fields are listed in transmission
order with no padding. Integers are little-endian. Unmarked fields occupy one
byte. `N` counts 36-byte text GUIDs without terminators. `n` counts UTF-16 code
units before the terminating zero. Both releases use compatibility byte 180.

| Hex | Bytes | Payload after the command |
| --- | ---: | --- |
| `00` | 42 + 36N | Version, local player count, i32 N, computer name (35 bytes), N GUIDs |
| `01` | 35 + 36N | u32 recipient ID, total slots, joined slots, four version bytes, four u32 owner IDs, u32 seed, i32 N, N GUIDs |
| `02` | 4 + 2n | Player slot, zero-terminated UTF-16LE name |
| `03` | 3 | Player slot, color index |
| `04` | 6 | Game type (score, time or deaths), u32 limit |
| `05` | 38 | Selected GUID as 36 characters and a zero terminator |
| `06` | 4 + 2n | Player slot, zero-terminated UTF-16LE chat text |
| `07` | 2 | Pregame countdown step |
| `08` | 3 | Peer index, readiness state (2 when the level is ready) |
| `09` | 6 | Host status (1 enables Start), u32 data (sent as zero) |
| `64` | 2 | Weapon mode (0 basic, 1 all) |

A joining client checks the recipient ID in the broadcast roster. A zero first
owner means rejection. The second owner field then holds 0 for a session in
progress, 1 for insufficient slots or 2 for no common level. The host enables
the Start prompt with `09`. Each peer later reports its own readiness with `08`.
The waiting dialog closes once all peers have reached the same state.

## Arena

A position is two signed 16-bit integers, x then y. A player state combines
the direction (left, right, up, down) with a base of 0 for movement, 4 for
stopping or 8 for facing. The attack and weapon-selection keys use separate
messages. `L` is the payload length supplied by the script.

| Hex | Bytes | Payload after the command |
| --- | ---: | --- |
| `0a` | 3 | Peer index, paused flag |
| `0b` | 2 | Completed flag (zero aborts the round) |
| `0c` | 3 | Player slot, weapon kind |
| `0d` | 7 | Player slot, movement state, position |
| `0e` | 2 | Player slot using the current weapon |
| `0f` | 8 | Victim slot, attacker slot, hit flags, position |
| `10` | 7 | Respawning slot, direction, position |
| `11` | 2 | Reloading slot |
| `12` | 3 | u16 seconds remaining |
| `13` | 5 | Shotgun position |
| `14` | 2 | Player taking the shotgun |
| `15` | 3 + L | u16 L, L bytes from the level script |
| `16` | 3 | Bonus kind, player starting the bonus |
| `17` | 3 | Bonus kind, player ending the bonus |
| `18` | 7 | Weapon kind, item slot, position |
| `19` | 4 | Item slot, weapon kind, player taking the item |

## Level scripts

`SetCommStream` retains the stream registered by the level. `SendCustomScriptPayload`
rewinds the supplied stream and reads its contents into command `15`. When the
session is playing and a stream is registered, receipt truncates that stream,
writes the payload, seeks to zero and calls level export 9 with the stream as
its only argument. See the [script dispatch tables](../engine/script_dispatch_table.md).

The interpretation belongs to the level. The stock Steel works script reads
the registered stream from global 3. The 8-bit script reads argument zero.
In 472 of the 760 archived community maps, a shared teleport helper writes a
command byte of 1, an actor byte and two signed 32-bit coordinates. The other
288 scripts contain no send operation.

## Identifiers

The 1.00, 1.20 and Combat Pillows 1.4 builds share application GUID
`414F0020-4B6A-11D4-8B08-444553540000`. The later builds use the application GUID
below. Their weapon-mode check compares each peer's version byte directly
against 11.

| `.rdata` addr | GUID                                            | Meaning                       |
|---|---|---|
| `0x00486d50` | `{D1EB6D20-8923-11D0-9D97-00A0C90A43CB}`        | `CLSID_DirectPlay`            |
| `0x00486d60` | `{0AB1C531-4745-11D1-A7A1-0000F803ABFC}`        | `IID_IDirectPlay4A`           |
| `0x00486d10` | `{2FE8F810-B2A5-11D0-A787-0000F803ABFC}`        | `CLSID_DirectPlayLobby`       |
| `0x00486d20` | `{2DB72491-652C-11D1-A7A8-0000F803ABFC}`        | `IID_IDirectPlayLobby3A`      |
| `0x00486d30` | `{36E95EE0-8577-11CF-960C-0080C7534E82}`        | `DPSPGUID_TCPIP`              |
| `0x00486d40` | `{685BC400-9D2C-11CF-A9CD-00AA006886E3}`        | `DPSPGUID_IPX`                |
| `0x00486cf0` | `{C4A54DA0-E0AF-11CF-9C4E-00A0C905425E}`        | `DPAID_INet` (hostname chunk) |
| `0x00486d00` | `{07D916C0-E0AF-11CF-9C4E-00A0C905425E}`        | `DPAID_ServiceProvider`       |
| `0x00481a50` | `{739ECD1D-7DDC-4116-8444-38F677CB329F}`        | **Bulánci application GUID**  |

The primary virtual tables for `CDSDirectPlay` and `CDSDirectPlaySender` are at
`0x4877e4` and `0x4877d4`. Entry 4 of the sender's `IDSRunnable` table at
`0x4877bc` points to `Run`. The [offline replay](../../scripts/frida/network_replay.py)
uses the command handlers and a local transport substitute. It never opens a
DirectPlay session.
