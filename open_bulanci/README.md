# Open Bulánci

Play Bulánci on a shared keyboard, over a LAN or in an online room. The Rust client renders the original 800 × 600 game with wgpu. The client, dedicated server and replay verifier all run the same 60 Hz simulation. The [six built-in levels](paks/base_levels/levels) are editable Luau scripts.

[Build for Android](docs/platforms.md#android) to play with touch controls, join a LAN or use a brokered room. Use Android’s file picker to import `.eap` maps and exchange `.obr` replays with desktop and browser players.

## Play an arena

Press **F4** at the menu, choose **Arény** on a touchscreen or click **Arenas** in the browser. Try a 5v5 bomb round on Castle, capture the flag in the Warehouse, play Team Deathmatch at the Market or survive a 100-player match in the Grove. **Broadcast** opens a camera director, a tactical map and instant replays.

The lobby has **11 arenas**, including six adaptations of the classic levels. Press **F** to find a map. Try **Rooftops** for running jumps, breakable skylights and fights on three overlapping floors. The [arena guide](docs/arenas.md) covers movement, buying gear, voting, servers and recordings.

On desktop, choose **Studio** to [edit a map](docs/studio.md), **F5** to playtest the draft and **Ctrl+B** to compile it. Press **O** in the lobby or drop a `.pack` file onto the lobby to open a [custom collection](docs/arenas.md#build-and-play-a-pack). The [art tools](tools/studio/README.md) turn rigged models into directional sprites and scenery.

## Play a local match

For a packaged build, keep `bulanci.dat` beside `bulanci_client` and launch the client. Copy any extra `.eap` maps into a `Maps` directory beside the data file. For a source build, run these commands from `open_bulanci` with Rust and the [platform prerequisites](docs/platforms.md) installed.

```sh
cargo build --locked --release -p bulanci_client -p bulanci_server -p bulanci_core --bins
./target/release/bulanci_client --data ../orig/bulanci.exe
```

On Windows, run `target\release\bulanci_client.exe`. If you set `CARGO_TARGET_DIR`, use its `release` directory instead. The examples below assume the programs are on your path and the game data is beside the client.

```sh
bulanci_client --level 2 --players 1
bulanci_client --level 3 --players 2 --mode kills --limit 10 --record steel.obr
bulanci_client --level ../orig/autobusy.eap --players 3 --mode time --limit 120
```

One local player starts training. For a match, choose kills, time in seconds or remaining lives. Level numbers 1 through 6 select Vybíjená, Na dobrou noc, Noční směna, Malárie, V zajetí 8-bitu and Exitus. Use `--weapons basic` for the shared shotgun or `--weapons all` for all weapons. Training always uses all weapons. Use `--maps DIR` to include a community map folder. Use `--mute` for silent play or `--help` for all options.

| Keyboard layout | Move | Fire | Change weapon |
| --- | --- | --- | --- |
| One player | Arrows | Space | C |
| First of two or three | E S D F | A | Q |
| Middle of three | I J K L | M | N |
| Last of two or three | Numpad 8 4 5 6 | Numpad 0 | Numpad 1 |

Press F1 for help and F2 for settings in the menu. Escape or Pause opens the pause dialog in a match. F3 toggles network statistics. F11 or Alt+Enter toggles fullscreen.

The renderer defaults to the original 32-bit display mode. Use `--rgb565` on desktop or `?rgb565` in the browser to reproduce the 16-bit fallback. Either mode can play the same recording.

## Play together

Match the client and server builds and install the same community map on each device. The native LAN browser discovers UDP hosts on the local network. You can also join a host directly by address. This protocol connects Rust clients. Legacy DirectPlay and IPX clients cannot join.

Use **Vytvořit** to host from the menu. Choose the total number of players, how many share this keyboard, and **Místní síť (LAN)** or **Internet**. For an Internet room, enter the broker address and a room code. Guests choose **Připojit se**. On a LAN, leave the address blank to find hosts or type the host's address.

Once connected, each player can edit their own name, color and controls. The host can change the rules and choose from the maps everyone has installed. Use distinct player names. When all seats are filled, the host presses **Start**, then each guest confirms with **Start**. Command-line hosts and dedicated servers start automatically when the room fills.

```sh
bulanci_client --host --players 1 --total 3 --level 1
bulanci_client --join 192.168.1.20 --players 2
```

For an online room, start a broker and give the other players its address and your room code. Run each client on a separate machine. Replace the example address with the broker's address.

```sh
bulanci_server --broker
bulanci_client --host --broker 192.168.1.20 --room blue --players 1 --total 2
bulanci_client --join --broker 192.168.1.20 --room blue --players 1
```

Native peers try direct UDP and can switch to a relay while playing. Browser clients use WebSockets. The broker runs the simulation for a browser-hosted room. The [multiplayer guide](server/README.md) covers dedicated servers, ports, room codes, connection recovery and hosting over HTTPS.

Press **F3** during an online match to see the route, ping and jitter over the last six seconds. **Vstup** shows how many ticks ahead the client schedules input. **Pozdě** counts ticks when the host applied different controls than the client sent. **Opravy** counts prediction rollbacks. See [how the game handles latency](server/README.md#how-the-game-handles-latency) for details.

Choose **Konec hry** in the pause menu to end the round for everyone. On the score screen, each connection can vote for a rematch. The next round starts when everyone is ready.

## Watch and verify a match

The client predicts local input and corrects its simulation when the host confirms each tick. A replay stores the starting state, confirmed input and commands, and a state hash for every tick. Use `--record FILE` to keep a recording. A dedicated server or browser-room broker can [record the matches it runs](server/README.md#server-recordings) with `--record-dir DIR`. Rematches receive separate filenames. You can play a recording on another platform with a compatible build and the same game data.

Matches longer than four hours continue in numbered files. Each part plays independently from the preceding part’s final state. With `--record steel.obr`, the second file is `steel-2.obr`. In the desktop menu, earlier parts are stored as `last-match-part-1.obr` and so on beside `last-match.obr`. In the browser, download each part from the toolbar before leaving the page or starting another match. Only the final part is kept for the next visit.

```sh
bulanci_client --replay steel.obr
bulanci_client --verify-replay steel.obr
```

Drag the replay bar with a mouse or finger to jump anywhere in the match. The white marker shows your destination and the gold line shows how far playback has verified. You can change the destination while it catches up.

| Key | Replay control |
| --- | --- |
| Space | Pause, resume or restart a finished match |
| Left and right | Skip back or forward five seconds |
| Home and End | Jump to the start or finish |
| Comma and period | Step back or forward one tick while paused |
| Up and down | Change playback speed from 1× to 8× |

Verification runs without opening a window or an audio device. For batch recordings, `--headless --ticks 600` and headless network matches also work without a graphics adapter. Add `--capture end.png` to render the final frame with wgpu.

To export a frame with the game HUD and no playback controls, run `bulanci_client --headless --replay steel.obr --ticks 600 --capture steel.png`. The client stops at the requested tick or the end of the recording, whichever comes first.

## Package the game

The packaging script extracts the game resources and player palette from the supplied Windows executable. The resulting `bulanci.dat` works with both native and browser builds.

```sh
python3 scripts/package.py --data ../orig/bulanci.exe --bin-dir target/release --out-dir ../build/rust/dist/desktop
rustup target add wasm32-unknown-unknown
python3 web/build_wasm.py
python3 scripts/package.py --data ../orig/bulanci.exe --web-dir ../build/rust/wasm/site --out-dir ../build/rust/dist/web
python3 -m http.server 8080 --bind 127.0.0.1 --directory ../build/rust/dist/web
```

Open [the local game](http://127.0.0.1:8080/). Select any extra maps and press **Play**. On a touchscreen use the stick and fire controls during play. To join the example broker room, append `?server=ws://192.168.1.20:34570&room=blue` to the page URL.

For offline play, serve the packaged site over HTTPS or localhost and choose **Save offline**. Once **Available offline** appears, you can reopen the game without a connection. Add it to your device’s home screen for a standalone window. Close all game tabs to finish an update. **Remove download** clears the game files and keeps your saved replay and settings.

The browser keeps the last match in IndexedDB when storage is available. You can play it again with **Záznam** in the game menu. Choose **Save replay** to keep a separate copy or to take the recording to another device. On the launch page, use **Watch replay** to load an `.obr` file.

See [platform checks](docs/platforms.md) for the workspace tests, replay comparisons and level script verification.
