# Audio Banks

Addresses and resource IDs refer to Bulánci v1.80 unless a different release is named.

## 1. CDSAudioBank and CDSWavStream resources

Each sound bank pairs an index with an audio source.

1. **`CDSAudioBank` (class 67, `res_0000065540_67_AudioBankIndex.bank.json`)**

   The bank index contains these little-endian fields in order.

     ```
     u32 bankResourceID + u32 skipBytes + u32 sampleCount + u32[sampleCount] byteLengths
     ```

   `CDSAudioBank::Deserialize` at `0x00429600` opens the source identified by
   `bankResourceID`. With an audio device active, it reads and discards a
   nonzero `skipBytes` before constructing the first `CDSAudioBankSample`.
   The loader scales the skip and each length separately with unsigned
   32-bit arithmetic, using `(sourceRate * bytes) / 22050`.

   The unpacker reports the index's original 22,050 Hz byte counts.
   The first `offsetInBank` equals `skipBytes`, and `totalBankBytes`
   includes that prefix. All five v1.80 banks have a zero skip and
   their 62 sample lengths account for all the source PCM.

2. **`CDSWavStream` (class 43, `res_0000065874_43_AudioBank.wav`)**

   The default bank `0x10004` references source `0x10152`, which holds 41
   samples of mono 16-bit PCM at 22,050 Hz. The unpacker adds a 44-byte
   RIFF/WAVE header. Sample `N` occupies this byte range in the WAV file.

     ```
     [44 + samples[N].offsetInBank, 44 + samples[N].offsetInBank + samples[N].byteLen)
     ```

### Earlier banks and MPX metadata

The class 67 layout also applies to Bulánci v1.00, v1.20 and Combat Pillows
1.4. Across those releases and their external EAPs, all 15 indexes backed by
class 48 have a 1,200-byte skip. The two backed by class 43 have zero skip.
The v1.20 loader passes the skip directly to the audio source at `0x00427b8d`.

Class 48 headers changed between releases. Offsets below start just after
the class marker. The encoded data follows the header.

| Release | Header fields in order | Data offset |
|---|---|---|
| v1.00, v1.20, Combat Pillows 1.4 | `u32 encodedBytes, u32 mpegHeader, u32 frameCount` | 12 |
| v1.80, v1.82 | `u32 encodedBytes, u32 pcmBytes, u16 channels, u16 bitsPerSample, u32 sampleRate` | 16 |

In v1.20 the reader at `0x00430ba0` checks the MPEG sync bits and derives
the output format from the frame header and count. The 15 indexed MPX
sources are mono MPEG-1 Layer III at 44,100 Hz. At the bank rate of
22,050 Hz, each 1,152-sample frame yields 576 mono 16-bit samples, or
1,152 bytes. Subtracting the skip and all indexed lengths from
`frameCount * 1152` leaves 4 to 964 bytes in each bank, less than one frame.

In v1.80 `CDSMpxStream::Deserialize` at `0x00433180` reads the PCM format
directly. The nine MPX sources are stereo at 44,100 Hz and 16 bits.
Each of the five sound banks uses a separate WAV source.

## 2. Playback

`GameSound::CreateSamplePlayer` at `0x00422430` returns a player for a
zero-based sample index. A null bank selects the application’s default
bank, `0x10004`. The usual short cue uses the effects channel (1), center
pan, no receiver and a static buffer. The music channel is 2.

- `GameSound::CreatePlayer` at `0x00422310` requests `DSBCAPS_STATIC` when
  `useStaticBuffer` is true. Short sources can also fit in a static buffer
  automatically. `CreateResourcePlayer` calls `Preload` regardless of this flag.
- `GameSound::PlayAndRelease` at `0x004223c0` starts playback and releases
  the caller’s reference. Its separate `loop` argument defaults to false.
- On completion, `CDSAudioPlayer::OnPlaybackTick` posts a `SoundEnded`
  notification. `CDSDirectSound::HandleEvent` at `0x0043cdc0` forwards
  the player to its receiver when requested. `CMenu::CloseAfterSound`
  uses this event to finish entering or exiting the game.

## 3. Balance and player volume

The setup slider runs from −50 to +50. `CSetupDlg` displays
`50 - balance` percent music and `50 + balance` percent effects.
`GameSound::SetBalance` at `0x004223e0` attenuates only the quieter
channel by 0.5 dB per step. At the midpoint both channels are at 0 dB.
At either endpoint the quieter channel is at −25 dB.

`CDSAudioPlayer::SetVolumePercent` at `0x0043a0d0` stores a separate
player percentage. `ApplyEffectiveVolume` at `0x0043a060` combines it
with the channel attenuation in hundredths of a decibel.

```c
effective = ((channelAttenuation + 10000) * volumePercent) / 100 - 10000;
```

At the midpoint, the menu music fade has these values.

| Player percent | DirectSound attenuation | Linear gain |
|---|---|---|
| 100 | 0 | 1.0 |
| 90 | −1000 | 0.3162 |
| 70 | −3000 | 0.03162 |

`CMenu::OnTimer` at `0x00424080` changes the percentage by one point
every 120 ms between 70 and 100. The menu trace is in
`scripts/frida/menu_audio_mixer_trace.js`.

## 4. Default bank (index 65540, source 65874)

The first 37 byte lengths match the v1.00 default bank. Combat Pillows
1.4 and v1.20 both have 38 matching lengths. In Combat Pillows, menu
command `0xfa` enters the fourth tab at `0x0041730c`, constructs the Help
dialog at `0x00417359` and passes slot `0x25` at `0x0041738a`. The v1.80
menu has three active tabs but retains the 79,360-byte Help slot. The
last three lengths match the separate vampire bank in v1.00
`level6.eap` (index `0x17500`) and v1.20 (index `0x10003`).

`CBulanek` selects a quip set from the actor’s slot. Vampire slots
`0x20` through `0x23` use the last three entries. On a non-blast death,
`OnDeath` at `0x0041f900` plays slot 22 or 23. `OnEvent` at `0x00420d40`
plays the victim’s quip when that sound ends, then notifies the attacker
when the victim’s quip ends. A blast sends the attacker notification
immediately. A visible attacker responds if its previous quip has finished.

The table uses `GameSample` names. Durations are the indexed byte lengths
divided by 44,100 bytes per second, rounded to milliseconds.

| Slot | GameSample | Unpacked file | Seconds | Trigger |
|---:|---|---|---:|---|
| 0 | `Switch` | `sample_00.wav` | 0.361 | `CSwitch::PlayHoverTrack` starts the hover animation. |
| 1 | `Player1Spawn` | `sample_01.wav` | 0.304 | Player 1 respawns. |
| 2 | `Player1Attacker` | `sample_02.wav` | 0.666 | Player 1 responds as the attacker. |
| 3 | `Player1Victim` | `sample_03.wav` | 1.054 | Player 1 responds as the victim. |
| 4 | `Player2Spawn` | `sample_04.wav` | 0.394 | Player 2 respawns. |
| 5 | `Player2Attacker` | `sample_05.wav` | 1.010 | Player 2 responds as the attacker. |
| 6 | `Player2Victim` | `sample_06.wav` | 0.482 | Player 2 responds as the victim. |
| 7 | `Player3Spawn` | `sample_07.wav` | 0.482 | Player 3 respawns. |
| 8 | `Player3Attacker` | `sample_08.wav` | 0.505 | Player 3 responds as the attacker. |
| 9 | `Player3Victim` | `sample_09.wav` | 0.447 | Player 3 responds as the victim. |
| 10 | `Player4Spawn` | `sample_10.wav` | 0.807 | Player 4 respawns. |
| 11 | `Player4Attacker` | `sample_11.wav` | 0.308 | Player 4 responds as the attacker. |
| 12 | `Player4Victim` | `sample_12.wav` | 0.392 | Player 4 responds as the victim. |
| 13 | `ShotgunFire` | `sample_13.wav` | 0.887 | Shotgun fires. |
| 14 | `RadioPress` | `sample_14.wav` | 0.209 | Radio button press. |
| 15 | `ShotgunPickup` | `sample_15.wav` | 0.570 | Shotgun pickup. |
| 16 | `Reload` | `sample_16.wav` | 0.583 | Pistol reload. |
| 17 | `StartStop` | `sample_17.wav` | 0.721 | Start light in `CGameCounter` and end of round in `CGaming::OnCommand`. |
| 18 | `Countdown` | `sample_18.wav` | 0.276 | Countdown light before the start. |
| 19 | `PistolEmpty` | `sample_19.wav` | 0.081 | Empty pistol trigger. |
| 20 | `IconClick` | `sample_20.wav` | 0.353 | Icon or dialog button click. |
| 21 | `PistolFire` | `sample_21.wav` | 0.200 | Pistol fires. |
| 22 | `ShotgunDeath` | `sample_22.wav` | 0.159 | Non-blast death with a shotgun attacker. |
| 23 | `Death` | `sample_23.wav` | 0.203 | Other non-blast death. |
| 24 | `History` | `sample_24.wav` | 1.714 | History tab opens. |
| 25 | `Exit` | `sample_25.wav` | 1.645 | Exit tab opens. |
| 26 | `Quit` | `sample_26.wav` | 2.083 | Quit the application after the cue ends. |
| 27 | `StartGame` | `sample_27.wav` | 1.944 | Start tab opens. |
| 28 | `Play` | `sample_28.wav` | 1.660 | Enter the game after the cue ends. |
| 29 | `Score` | `sample_29.wav` | 2.990 | `CScore` plays this once on the music channel. |
| 30 | `VolumePreview` | `sample_30.wav` | 1.469 | `CVolume` previews the mix, looping while it holds mouse capture. |
| 31 | `TimeBonus` | `sample_31.wav` | 1.001 | Player slot 0 collects extra time. |
| 32 | `Invisibility` | `sample_32.wav` | 0.440 | Player slot 0 collects invisibility. |
| 33 | `UnlimitedAmmo` | `sample_33.wav` | 1.036 | Player slot 0 collects unlimited ammunition. |
| 34 | `OpponentBonus` | `sample_34.wav` | 0.781 | Another player collects a bonus. |
| 35 | `Invulnerability` | `sample_35.wav` | 0.951 | Player slot 0 collects invulnerability. |
| 36 | `Teleport` | `sample_36.wav` | 0.087 | `CBulanek::TeleportTo` successfully creates a teleport pair. |
| 37 | `Help` | `sample_37.wav` | 1.800 | Combat Pillows opens Help. The slot remains in v1.80. |
| 38 | `VampireSpawn` | `sample_38.wav` | 1.495 | Vampire respawns. |
| 39 | `VampireAttacker` | `sample_39.wav` | 1.329 | Vampire responds as the attacker. |
| 40 | `VampireVictim` | `sample_40.wav` | 1.294 | Vampire responds as the victim. |

## 5. Weapon and level banks

`CGaming` loads `GameSound::effectsBank` (index `0x10003`) independently
of the level script. `CExplosion` and the mine, machine gun and rocket
launcher use this bank. The pistol and shotgun use the default bank.

### Weapon effects (index 65539, source 65873)

All eight lengths match the v1.00 `weapons.eap` index `0x17000`.
The slot assignments follow `CWeapon::Sound`, `CBulanek::PlayPickupSound`
and `CWeapon::OnFrameMarker`.

| Slot | Unpacked file | Seconds | Trigger |
|---:|---|---:|---|
| 0 | `sample_00.wav` | 0.198 | Mine pickup |
| 1 | `sample_01.wav` | 1.083 | Explosion |
| 2 | `sample_02.wav` | 0.468 | Machine gun pickup |
| 3 | `sample_03.wav` | 0.101 | Machine gun burst |
| 4 | `sample_04.wav` | 0.348 | Final shot of a burst |
| 5 | `sample_05.wav` | 0.231 | Rocket launcher pickup |
| 6 | `sample_06.wav` | 0.382 | No identified v1.80 weapon call site |
| 7 | `sample_07.wav` | 1.425 | Rocket launch |

### Level scripts

`CLevelScript::OpSetMusic` (opcode `0x36`, `0x0041bb00`) reads the music ID and bank
index. `CGaming::SetMusicAndSoundBank` at `0x0041ba60` replaces the level’s
`soundBank` only for a nonzero index. A missing bank selects the application
default through `CreateSamplePlayer`.

`CLevelScript::OpPlaySlotSound` (opcode `0x41`, `0x00418950`) reads a sample index
followed by an entity slot. `CGaming::TriggerLevelScriptSound` at
`0x00418000` pans the sample using the horizontal center of the entity,
or the world collision rectangle for an obstacle. A missing entity
leaves the pan centered. Older script listings call this operation
`engine.spawnAtView(sample, slot)`.

| Bank index | Source | Level | Music ID | Script ID | Sample durations in slot order (seconds) |
|---:|---:|---|---:|---:|---|
| 65536 | 65870 | V zajetí 8-bitu / 8-bit | 65864 | 65859 | 0.285, 0.156, 0.419, 0.244, 0.666 |
| 65537 | 65871 | Na dobrou noc / Bedtime Story | 65868 | 65856 | 0.514, 0.332, 0.202, 0.235, 0.466 |
| 65538 | 65872 | Noční směna / Steel Works | 65863 | 65857 | 4.090, 0.429, 0.380 |

The 8-bit script plays samples 0, 1 and 2 at entity slot 9 and takes the
slot for samples 3 and 4 from a local variable. Bedtime Story plays samples
0 and 2 at slot 4, sample 1 at slot 6, and samples 3 and 4 at slot 9.
Steel Works plays sample 0 with slot 255 and calculates the entity slots
for samples 1 and 2 at runtime.
