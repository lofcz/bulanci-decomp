# Bulánci audio trace

`bulanci_audio_logger.js` records sample-player creation, bank loads,
teleport attempts, projectile contacts and attacker quip selection in
Bulánci v1.80. It uses the original executable’s 32-bit layout and adjusts
addresses for the loaded module base. A player creation record alone
cannot establish whether a sound was played or heard.

## Running

From the repository root with Frida installed, use the PowerShell launcher

```powershell
.\scripts\frida\run_audio_logger.ps1 -Target orig -OutputFile audio.log
```

or its cmd equivalent

```bat
scripts\frida\run_audio_logger.cmd orig audio.log
```

Both launchers also accept `instrumented` for a matching instrumented
binary. To add the menu trace, load both scripts in Frida.

```powershell
frida -l scripts\frida\bulanci_audio_logger.js `
      -l scripts\frida\menu_hover_audio_trace.js `
      -f orig\bulanci.exe -o audio.log
```

## Reading records

The log mixes terminal messages and JSON records. Each record has an
event name `ev`, a sequence number `n` and the engine clock `t` in
milliseconds. The logger keeps the original event names for existing
readers. Two names describe earlier guesses about the hooked methods.

| Event | Actual call and fields |
|---|---|
| `OnTakeDamage` | `CBulanek::TeleportTo(x, y, allowOccupied)` at `0x0041db00`. The logged `force` flag skips the fixed destination occupancy check. `conditionsMet` checks entry guards. `started` is the boolean return value. A successful teleport requests default slot 36 before this event is emitted. |
| `GetHitQuipSlot` | `CBulanek::GetAttackerQuipSlot` at `0x004166b0`. `bulanek.slot` is the actor slot, `quipIndex` selects an entry, and `slot` is the resulting sample number. |
| `Shot_ResolveHit` | `CShot::ResolveHit` at `0x0041dd70`. `target` identifies the contacted view. Only a `CBulanek` has a `victim` snapshot. `shot.shotType` is the projectile kind. |
| `TriggerBankSample` | `GameSound::CreateSamplePlayer` at `0x00422430`. The inputs are `channel`, `bankPtr`, `slot`, `pan`, `receiver` and `useStaticBuffer`. Looping is set separately when playback starts. |
| `Bank_Deserialize` | `CDSAudioBank::Deserialize` at `0x00429600`. `bankPtr` is the owning bank, `facetPtr` the streamable interface, `pSlots` the sample array and `slotCount` its size. |
| `SetMusicAndSound` | `CGaming::SetMusicAndSoundBank` at `0x0041ba60`. `mp3Res` and `bankIndexRes` are the requested resources. A zero bank index leaves the level bank unchanged. `activeBankId` identifies the resulting bank when known. |

For a sample request, `bankId` is the index and `sourceId` is the WAV
resource. A null bank pointer selects the application default (65540 →
65874). Weapons use a separate bank (65539 → 65873). The three scripted
banks occupy 65536–65538. Interpret `slot` within its bank. `slotWav` is
the corresponding unpacker path and may refer to a file that has never
been extracted.

The attacker table at `0x004aef88` contains four entries, 2, 5, 8 and
11. Actor slots `0x20`–`0x23` select sample 39 directly. The adjacent
tables hold spawn and victim samples. See the [complete bank map](../../docs/formats/audio_banks.md)
for the death and response sequence.

To inspect an existing log, filter the JSON lines before using `jq`.

```bash
grep '^{' audio.log | jq 'select(.ev == "GetHitQuipSlot" and .tableMatch == false)'
grep '^{' audio.log | jq 'select(.ev == "OnTakeDamage") | {x, y, force, started}'
grep '^{' audio.log | jq 'select(.ev == "TriggerBankSample") | {bankId, sourceId, slot, slotName, pan}'
```

### Compatibility and RPC

Existing consumers can still read `category`, `attenDb`, `evtTgt` and
`loopArm` for the channel, pan, receiver and raw static-buffer argument.
In actor snapshots, `bSlotKind` holds the quip index, `bHitStun` the
teleport flag and `nLivesRemaining` the remaining hits. The `score` event
reports the logger’s difference between credited kills and deaths.

`dumpLive()`, `banks()`, `quipTable()` and `scoreboard()` return JSON
strings. The existing `setNLives(n, slot)` RPC changes the initial hit
count for newly constructed actors. It is disabled by default.
`nLivesStatus()` reports its state. `die()` exits the process.

`gameModes()` reads the three Czech labels, prompts and rules from the
running executable. Its default limits come from `CBulanciConfigStore`.

The `seed` records follow the same value from `CGame::OpenNetworkSession`
through `CGame::StartGame` to the arena constructor and `srand`. The host
uses the game clock when opening a session. A joining player receives the
host’s seed. The session record retains its old `CMenu_OpenNetworkSession`
label in `where` and identifies the owning class in `method`.
