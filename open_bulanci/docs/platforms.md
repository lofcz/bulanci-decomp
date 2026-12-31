# Platform checks

The [Open Bulánci workflow](../../.github/workflows/open-bulanci.yml) builds from the committed Cargo lockfile with Rust 1.100.0. Native jobs check the Rust host before building, so an Intel macOS job cannot stand in for Apple Silicon. The runner architectures follow [GitHub's hosted runner table](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).

| Runner | Rust target | Checks |
| --- | --- | --- |
| Ubuntu 24.04 | `x86_64-unknown-linux-gnu` | Workspace, replay traces, software Vulkan, script comparison |
| Ubuntu 24.04 Arm | `aarch64-unknown-linux-gnu` | Workspace, replay traces and software Vulkan |
| macOS 15 | `aarch64-apple-darwin` | Workspace, replay traces and extracted app bundle |
| Windows 2025 | `x86_64-pc-windows-msvc` | Workspace and replay traces |
| Ubuntu 24.04 | `wasm32-unknown-unknown` | Extracted browser ZIP, map catalog, native replay verification and simulation identity |
| Ubuntu 24.04 | `aarch64-linux-android`, `x86_64-linux-android` | APK signature, archive, ABI and 16 KiB native library alignment |

## Native builds

Run these commands from `open_bulanci` with the platform C and C++ toolchain installed. Use Apple Command Line Tools on macOS, Visual Studio C++ Build Tools on Windows, or a Linux compiler with `pkg-config` and ALSA development headers. Set `BULANCI_MUTE=1` for silent tests.

```sh
cargo build --locked --workspace
cargo test --locked --workspace --all-targets --no-fail-fast
```

The tests read the tracked `orig/bulanci.exe` and `orig/*.eap` as data. Both Linux jobs use Mesa's Lavapipe Vulkan driver to record a 600-tick training session twice, first with the original executable as data and then with a packaged `bulanci.dat`. Each job verifies the replay and compares both recordings and final frames byte for byte. CI also compares the final frames between Linux x64 and Arm64.

The Linux x64 job rebuilds the menu and level packs and checks them against the committed files. It runs the client library's ignored tests, `guard_reference` and `training_reference` serially. These cover rendering, playback, media decoding, training, local duels and the 8-bit guard encounter. The separate `arena_reference` integration tests and `levels_corpus` scan need local captures or community archives outside the repository.

The browser job extracts the ZIP, compares its files against the packaging directory and verifies six classic and six arena recordings from native builds with the extracted WebAssembly module.

The packaging tests rebuild `bulanci.dat` from versions 1.80 and 1.82. They decompress every resource, check that only the embedded program was replaced with `PLAYER.PAL`, and verify desktop and browser ZIP contents. Run them with `python3 -B -m unittest discover -s scripts -p test_package.py`.

## macOS app

On a Mac with Python 3.11 or newer, build the release client and package it for Finder.

```sh
cargo build --locked --release -p bulanci_client -p bulanci_server -p bulanci_core --bins
python3 -B scripts/package.py --data ../orig/bulanci.exe --macos-dir target/release --out-dir dist/mac --zip dist/mac.zip
```

The packager applies an ad hoc signature on macOS and puts the server beside `Open Bulánci.app`. Put community maps in a `Maps` folder next to the app or in `~/Library/Application Support/OpenBulanci/Maps`. The app looks up `bulanci.dat` in its own Resources directory even after a move or rename.

## Android

The APK contains the game archive, a native wgpu client and a small Android activity for the keyboard and file picker. It runs on 64-bit ARM and x86 devices from Android 8 (API 26). Install a JDK, Python 3.11 or newer, and the Android SDK command-line tools. Set `ANDROID_HOME` to the SDK directory.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
sdkmanager "platform-tools" "platforms;android-35" "build-tools;35.0.0" "ndk;28.2.13676358"
python3 -B scripts/package_android.py --data ../orig/bulanci.exe --out ../build/rust/dist/bulanci.apk
adb install -r ../build/rust/dist/bulanci.apk
```

The packager uses the Android debug key for local installation. Use `--unsigned` to sign separately or `--abi arm64-v8a` to build for ARM alone. For silent testing append `--launch --mute` to the packaging command. Arguments following `--launch` are stored in that APK. Relative paths start in the game's files directory. For example, `--launch --mute --level 2 --players 2 --record round.obr --ticks 600` saves a ten-second recording next to `last-match.obr`. A relative `.eap` filename also looks in the selected maps folder.

Tap a text field to edit it with the Android keyboard. Use the left stick to move, the crosshair to shoot and the arrows to switch weapons. Android Back opens pause during play.

For a custom arena collection, pass `--pack workshop.pack` before `--launch` when packaging. Install that build on each Android device and use the same `.pack` on the server and other clients. The APK embeds one arena collection. To play the built-in collection again, install a build made without the pack option.

Tap **ARÉNY** on the main menu for arena games. Hold the left stick near its center to walk quietly. Drag the right stick to aim and fire. Tap the weapon strip to pick a weapon, then use the crosshair button beside the left stick to toggle the sniper scope. In team games, tap the pin to mark your position or drag it to point out a location while firing.

Choose **Mapa...** in the local setup screen to import a community `.eap` map. The game checks the file and selects the imported map. To play online, import the same map on each device before joining.

Choose **Uložit** on the score screen to save a copy of the recording. **Záznam** in setup lets you play or save the most recent match, or open another `.obr` file with **Otevřít**. Drag the playback bar to seek, tap the center button to pause, or use the arrows to skip five seconds.

In the arena lobby, tap **Replay last match** to watch your last local match or **Open** to choose a recording. Both file pickers accept classic and arena `.obr` files. Use a game build with the same simulation as the recording.

Android Files can open a recording directly when its provider includes the `.obr` extension or the replay media type. Some Downloads providers pass only a numeric ID and a generic file type. If tapping the file gives “Can’t open file”, choose **Share** and select **Open Bulánci**, or use **Open** in the arena lobby. If a match is active, the recording waits until you return to the menu.

The game scans its own `Maps` directory at startup and saves the most recent classic and arena matches separately. After playing each mode, you can transfer the files with ADB.

```sh
adb push my-level.eap /sdcard/Android/data/org.openbulanci.game/files/Maps/
adb pull /sdcard/Android/data/org.openbulanci.game/files/last-match.obr
bulanci_client --verify-replay last-match.obr
adb pull /sdcard/Android/data/org.openbulanci.game/files/last-arena.obr
bulanci_client --verify-replay last-arena.obr
```

## Cross-play checks

The `crossplay` test runs a two-player timed network match on every built-in level. The same inputs drive movement, shooting, weapon changes, a pause and a resume. It also runs [all five arena modes](arenas.md) and a second 5v5 game with round purchases. The arena inputs cover a change of seat control, a jump, team radio and a 100-player start. Each host saves and decodes each replay in memory and verifies every tick.

To compare two builds locally, run this on each host and compare the two lines of output.

```sh
export BULANCI_CROSSPLAY_TRACE="$(mktemp)"
cargo test --locked --workspace --test crossplay
cat "$BULANCI_CROSSPLAY_TRACE"
```

Each line contains the classic simulation identifier and a digest covering the recordings, arena simulation and wire protocol. CI requires an exact match across native hosts. With a browser build available, the following commands load the shipped WebAssembly module in Node, check the simulation identifier, replay all twelve native recordings through the final state hash and ensure truncated recordings are rejected.

```sh
export BULANCI_CROSSPLAY_TRACE="$(mktemp)"
export BULANCI_CROSSPLAY_REPLAYS="$(mktemp -d)"
cargo test --locked -p bulanci_core --test crossplay
node web/verify_replays.mjs
```

To include native touch input, keep the same build and environment and capture the stick, jump, scope and grenade tests in a fresh directory. The verifier checks each recording against its native final state and rejects truncated recordings and incompatible simulation identifiers.

```sh
export BULANCI_TOUCH_CAPTURE_DIR="$(mktemp -d)"
cargo test --locked -p bulanci_client --lib -- competition::play::tests::analog:: --include-ignored --test-threads=1
node web/verify_replays.mjs
```

Omit `--include-ignored` on hosts without a graphics adapter. This skips the rendered touch scenarios. Pass the extracted browser directory as the first argument to `web/verify_replays.mjs` to test a packaged build.

## Script comparisons

Python reads the CDSScript resources directly from the executable. No unpacked directory is required. The following commands generate community scripts in a temporary directory, exercise them in each network role, and compare the six handwritten levels against the original callback traces.

```sh
python3 -B -m unittest discover -s asset_pipeline -p test_asm_to_luau.py
export BULANCI_MAP_SCRIPTS="$(mktemp -d)"
python3 -B asset_pipeline/asm_to_luau.py --maps ../orig "$BULANCI_MAP_SCRIPTS"
cargo test --locked --workspace --test level_scripts -- --include-ignored --nocapture
```

## Browser build

```sh
rustup target add wasm32-unknown-unknown
python3 web/build_wasm.py
```

The builder uses Python 3.12 or later and caches its pinned WASI SDK and wasm-bindgen tools under `../build/rust/wasm`. The output is in `../build/rust/wasm/site`. The CI smoke test loads the emitted JavaScript and WebAssembly together in Node and reads the initial replay buffer through Rust. The browser client uses WebGPU when the browser exposes a working adapter and falls back to WebGL 2 otherwise. The same wgpu sprite pipelines render both paths. Audio uses the Web Audio API.
