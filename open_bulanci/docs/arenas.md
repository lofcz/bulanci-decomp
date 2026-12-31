# Arenas

Open **Arény** from the main menu with F4 or choose **Arenas** in the browser. Choose **Local** to practise, **Host** to run a match, **LAN** to browse nearby games or **Join** for a server address or room code. **Play** takes a seat. **Broadcast** opens the observer dashboard. Bots fill vacant seats.

The lobby includes 11 maps. Six use the original levels’ scenery and scripted encounters in a new 3D layout. The five purpose-built arenas add longer approaches, stacked decks, jumps and new objective sites. Classic matches still run the original six level scripts and community `.eap` maps with their own rules.

## Choose a map or pack

Press **F** or **/** to search by title, short name, slug or a number such as `#10`. You can omit accents. Select **Bots** to switch between mixed opponents and a fixed skill. For a repeatable test, pass `--bot-skill 300 --seed 91`. Skills range from 100 to 500. Zero mixes strengths.

On desktop, press **O** or choose **Packs**. Drop a `.pack` file onto the lobby or keep files in `Maps` or `Packs` beside the game. Choose a file and press **Enter** to check it. Switching packs restarts the client in the lobby. Return to this menu and select **Built-in arenas** to switch back. The active pack’s short identifier appears at the top.

For browser play, choose **Arena pack** before starting. On Android, include the pack [when building the APK](platforms.md#android). The host, players and observers need the same pack and build. A custom recording needs the pack used to record it.

## Start a match

Run the [client](../README.md#play-a-local-match) from a packaged build or a matching client and server checkout.

```sh
bulanci_client --arenas
bulanci_client --arena tdm --map fair --limit 30
bulanci_client --arena competitive --map rooftops --bot-skill 400
bulanci_client --arena ctf --map mill --total 8
bulanci_client --arena competitive --economy --map castle --record final.obr
bulanci_client --arena lives --total 4 --limit 5
bulanci_client --arena royale --camera overview --seed 441
```

| Mode | Default seats | Objective | Default map |
| --- | ---: | --- | --- |
| `tdm` | 12 | Reach 50 kills as a team | Market (`fair`) |
| `ctf` | 12 | Return three enemy flags while your own is home | Warehouse (`mill`) |
| `competitive` | 10 | Win 16 rounds, switching sides after 15 | Warehouse |
| `lives` | 8 | Be the last player with lives left. Everyone starts with three | Market |
| `royale` | 100 | Survive the contracting zone. Find ammunition and health in supply crates | Grove (`grove`) |

**Castle** (`castle`) has three overlapping levels. Check the floor indicator on the radar when crossing under a bridge. A shot into the gallery can pass over the players below it. Shoot a lamp to knock out its light until the next round.

`--total` includes bots. Choose 2–100 seats outside competitive play. `--limit` sets kills, captures, rounds to win, lives or the zone schedule in seconds, respectively. A standard 5v5 game can finish tied at 15–15.

On desktop, Arenas and Studio follow the window resolution up to 1600×1200. Android and browser builds scale up to 1200×900 automatically. For a fixed resolution, use `--arena-scale 1.8` for 1440×1080 or `--arena-scale 1` for 800×600. Classic play stays at 800×600. The field of view is the same at every resolution.

### Competitive rounds

Choose **Full arsenal** to start with every weapon or switch **Loadout** to **Round buys** (`--economy`). With buying enabled, use **I** during the 12-second countdown. Tap a price or use the arrow keys and Enter to buy. Each half starts with a pistol and $800. Purchases refill a weapon and equip it. Mines come with a detonator. Survivors carry ammunition into the next round. Kills, objectives, round results and consecutive losses affect payouts. Balances cap at $16,000.

Attackers have 115 seconds to reach A or B. Stand on the site and hold **E** for three seconds to plant. **G** passes the charge forward. Defenders have 40 seconds after the plant. Hold **E** by the charge for ten seconds to defuse it, or five with the kit. Jumping interrupts either action. After the plant, defenders still have to defuse if all attackers fall.

### Movement and cover

On **Rooftops** (`rooftops`), reach the high deck up the ramps or chain two running jumps over the laundry yard. A standing jump reaches a lower ledge. You can steer a little in the air or land on a teammate for a boost. Walk to keep quiet, then stop to steady a shot. The spread indicator widens when you sprint or jump. Fire short bursts or compensate for the weapon’s recoil while firing continuously.

Bullets can lose power passing through thin material. Multiple obstructions add resistance. A pane that stops a pistol round can still crack and break on the next shot. Damage a support to drop its load. A falling crate can crush a player and break the next support. Heavier cover costs more dash speed to smash through. Loose splinters and glass fragments are visual effects.

## Controls

| Input | Action |
| --- | --- |
| WASD or arrows | Move. Hold Shift to walk quietly |
| Mouse, left click | Aim and fire. Aim at a player or lamp to match its height. Grenade aiming also traces the floor |
| Right click, mouse wheel | Toggle scope, adjust zoom |
| Space, V | Dash on a two-second cooldown, jump |
| I, Q or C | Open the weapon panel, cycle equipped weapons |
| 1 through 5 | Pistol, shotgun, machine gun, rocket, mine |
| 6 through 0 | Detonator, sniper rifle, flash, smoke, explosive grenade |
| F, X | Mark a location or warn teammates about danger |
| B, Y, N | Propose a map change or kick, vote yes, vote no |
| Tab, Page Up or Page Down | Show scores and turn pages |
| H, F3, Esc | Help, network statistics, match menu |
| F9 | Switch between playing and observing in a local match |

Press **F2** to rebind actions, change walk and scope between hold and toggle, or set the wheel to jump. With wheel jump active, use **Alt** and the wheel to zoom. **Apply** saves these choices locally.

On touchscreens use the left stick for movement. Walk using the inner ring. Drag the right stick a little to aim and farther to fire. With a grenade, set the range and release to throw. Pull back to the center to cancel. Tap the weapon strip to equip gear. Pinch to zoom. Tap the team marker to mark your position, or drag it to the destination and release. A visible enemy under the marker produces a danger callout. Marking keeps your firing direction intact.

Press **B** to open voting. Use **F** to search for a map or an eligible player. Only connected human players vote. The eligible voters are fixed when a ballot opens. A kick vote is limited to the target’s team. Ballots last 15 seconds. The scoreboard and vote controls remain available while spectating after death.

## Watch a match

Select **Broadcast** or pass `--observer`. The online broadcast has a three-second delay. Eliminated players in team modes can follow teammates with Q and E. Broadcast controls also work on recordings.

| Input | Broadcast action |
| --- | --- |
| 1 through 5 | Director, follow, overview, free camera, macro |
| Q or E, G | Cycle players, track a grenade |
| WASD, Z or X, wheel | Pan, rotate, zoom |
| M, up or down arrows | Open the tactical map and switch floors |
| R, J or K | Replay a highlight, visit the previous or next event |
| Space, left or right arrows | Pause or resume, skip three seconds |
| [ or ] | Change replay speed |
| Home, End, L | Go to the start, go to the end, return to live play |
| B, P | Open the event list, filter it by player |
| V, H | Hide the interface, view controls |

Drag the timeline to seek. In the event list, select a kill, objective or round and press **Enter** to watch the lead-up. In recordings, comma and period step by a single simulation tick. The local player or native host can use **Replay last match** from the lobby. A joining player receives a filtered view. Use the host’s recording to review the whole match.

```sh
bulanci_client --replay final.obr --camera auto
bulanci_client --verify-replay final.obr
```

Recordings store the settings, seat changes, actual commands including bot decisions and a state digest for every tick. Use a matching build and pack. Add `--pack file.pack` to either replay command for a custom arena. Arena files start with `OBRA` and keep a simulation identifier separate from the live protocol version. Changing a transport implementation alone does not invalidate a recording.

## Host and join

Run the following on the server. It waits for one player, accepts native UDP on 34571 and WebSocket connections on TCP 34572, and saves matches under `replays`. Set `--wait 0` for a continuous bot match or `--once` to stop after one game. Use `--no-lan` to suppress discovery or `--no-ws` to disable the browser gateway.

```sh
bulanci_server --arena competitive --economy --map castle --name Castle --record-dir replays
```

Substitute the server’s address in the examples. The host chooses the rules.

```sh
bulanci_client --arena competitive --join 192.168.1.20:34571 --name Alice
bulanci_client --arena competitive --join 192.168.1.20:34571 --observer
```

For a room, start the broker and run the next two commands on different clients. A native host runs the game and can connect directly to peers over UDP. The broker can relay traffic when a direct connection fails. `--relay-only` forces the relay path.

```sh
bulanci_server --broker --hosted-rooms 4
bulanci_client --arena ctf --host --broker 192.168.1.20:34569 --room blue
bulanci_client --arena ctf --join --broker 192.168.1.20:34569 --room blue
```

For custom arenas, add `--pack file.pack` to each client and to the game server or broker hosting the room.

The [browser client](platforms.md#browser-build) also accepts launch options in the URL. Browser hosts request an authoritative room on the broker. The broker shares its hosted-room limit between classic games and arenas. Hosts can reconnect for 30 seconds after losing the connection.

| Browser action | Query |
| --- | --- |
| Local practice | `?arena=competitive&map=castle&economy` |
| Direct | `?arena=tdm&server=ws://127.0.0.1:34572` |
| Watch | `?arena=tdm&server=ws://127.0.0.1:34572&observer&camera=macro` |
| Host a room | `?arena=ctf&server=ws://127.0.0.1:34570&room=blue&host` |
| Join a room | `?arena=ctf&server=ws://127.0.0.1:34570&room=blue` |

These are local examples. Use a secure WebSocket endpoint on HTTPS. Browsers cannot discover LAN servers or open native UDP sockets.

## How proximity works

A match advances at 60 ticks per second on one authority. Clients predict their own movement, correct from acknowledged commands and interpolate remote actors. A snapshot normally leaves every three ticks. A delta references a frame the receiver has acknowledged. Recording follows authoritative commands and seat changes. A stalled client does not stall the other 99 seats.

| Question | Where to look |
| --- | --- |
| Who could see or hear this region? | [Map compiler](../tools/map_builder/visibility.rs) builds a potentially visible set (PVS) and a potentially audible set (PAS) per region. Sound can pass around a corner through a shared opening at ear height. |
| Who actually sees a player? | [Interest filtering](../core/src/arena/net/interest.rs) checks nearby cells, sight range, flash, geometry and accumulated smoke along the ray. Opponents receive public scores, visible movement and the drawn weapon. Ammunition, money and weapon cooldowns stay private to the team. |
| What if a shooter is behind a wall? | [Acoustics](../core/src/arena/map/acoustics.rs) measures from the ear in three dimensions. Obstruction reduces range. Hidden sounds carry coarse direction and strength. Nearby footsteps in the same sector share a cue. |
| Which objects can collide? | [Spatial partition](../core/src/arena/combat/spatial.rs) narrows the candidate set. [Motion](../core/src/arena/combat/motion.rs) resolves ground, wall and ceiling contacts. [Ordnance](../core/src/arena/combat/ordnance.rs) handles impacts and fuses. |
| How does a delayed shot work? | The authority bounds rewind to 12 ticks. [Combat](../core/src/arena/combat.rs) uses historical positions and checks sight for the sniper shot. A previous life cannot be hit after a respawn. |

The separation follows the CS:GO recipient filters, multicast selection, visibility compiler and shared movement code. This engine uses the baked arena regions and fixed-step Bulánci simulation. It has no dependency on a Source checkout. For background on 100-player servers see [Epic’s replication graph overview](https://www.unrealengine.com/tech-blog/replication-graph-overview-and-proper-replication-methods).

## Build and play a pack

Choose a map and click **Studio** in the desktop lobby. **Ctrl+S** saves editable JSON. **F5** tests the current draft. **Ctrl+B** compiles one file and **Ctrl+Shift+B** opens the multi-map pack builder. See the [editor controls](studio.md) for object placement, diagnostics and the inspector.

The command-line compiler can export the bundled sources, replace selected entries or build a complete collection with its own map list. Export into a new directory. Edit the JSON, Luau or art there, then compile it.

```sh
arena_pack --export workshop
arena_pack --standalone workshop workshop.pack
arena_pack --inspect workshop.pack
bulanci_client --pack workshop.pack --arenas
bulanci_server --pack workshop.pack --arena ctf --map mill --record-dir replays
```

To add a single map or replace an existing slot, use `arena_pack Maps/my_map.json local.pack`. To extract a custom pack, use `arena_pack --export local.pack local-sources`. Rebuilding generates navigation, sight and sound tables. For a standalone map list, number the maps from zero and set the five defaults in `rotation.json`.

The [map guide](../tools/map_builder/README.md) covers 3D geometry, materials and importing community maps. See [Rooftops](../content/maps/rooftops.json) for stacked walkways and tunnels. The [art guide](../tools/studio/README.md) covers Sculta rigs, UVs, sprites, normal maps and depth.

## Check a match

Run from `open_bulanci`.

```sh
python3 tools/map_builder/build.py --check
cargo test --locked --release -p bulanci_core --lib -- arena::
cargo test --locked --release -p bulanci_core --test arena_wire
cargo run --locked --release -p bulanci_core --example arena_profile -- royale 3600
cargo run --locked --release -p bulanci_core --example arena_udp -- rooftops tdm 3600 5 realtime lan
```

After editing JSON, rebuild the pack and use it on all clients and the server. Use `--author` only to replace map JSON from the Python layouts. The profile includes bot simulation, in-process replication and replay verification. Use the [platform checks](platforms.md#cross-play-checks) to compare native and browser playback.

The [weapon and movement guide](weapon-tuning.md) shows how to change recoil, accuracy, jump speed and cooldowns in a custom pack and verify the resulting replay.
