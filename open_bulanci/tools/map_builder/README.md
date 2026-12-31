# Map sources

Run these commands from `open_bulanci` with Rust and Cargo installed. The client, server and Studio use the same [map sources](../../content/maps). The pack compiler builds navigation, visibility and sound tables.

## Build and play a map

The checked-in meshes and textures are ready to use. Build a pack from your JSON edits, list its map IDs and start a muted team match.

```sh
mkdir -p ../build
cargo run --locked -p bulanci_core --bin arena_pack -- content ../build/arenas.pack
cargo run --locked -p bulanci_core --bin arena_pack -- --inspect ../build/arenas.pack
cargo run --locked -p bulanci_client --bin bulanci_client -- \
  --data ../orig/bulanci.exe --mute --pack ../build/arenas.pack \
  --map retail_steel_works --arena tdm
```

To open Steel Works in Studio, replace `--map retail_steel_works --arena tdm` with `--editor content/maps/retail_steel_works.json`.

## Regenerate the six retail scenes

**Save hand edits first.** The exporter reads each map's `art.json` and replaces the floor, sprite atlas and animation sheets. `--author` replaces the selected map JSON. Use `--check` alone to validate your edits without writing files.

```sh
mkdir -p ../build
cargo run --locked -p bulanci_client --example retail_art -- ../orig/bulanci.exe
python3 tools/map_builder/build.py --author \
  retail_dj_slaughter retail_bedtime_story retail_steel_works \
  retail_malaria retail_eight_bit retail_exitus
python3 tools/map_builder/build.py --check
cargo run --locked -p bulanci_core --bin arena_pack -- content ../build/arenas.pack
```

Edit [retail.py](retail.py) for terrain, triggers and collision. Edit [content/scene](../../content/scene) for mesh placements. `--author` combines both. With the supplied executable we reproduced all 42 generated art files and six map JSON files byte for byte.

The six arena layouts have fixed cover, team starts, sites and 100 landing positions. Classic mode retains its Luau layouts and random scenery.

The 55° camera projects the 800 × 515 painted playfield onto 56 × 44 cells of 32 units each. To raise a point by `z`, use `vertex(x, y, z)`. It shifts the point along Y by `z / tan(55°)`, preserving its painted position.

If you changed a Sculta or GLB prop, follow the [Studio setup](../studio/README.md#rebuild-locally), then run these commands from `open_bulanci` with that environment active. A relative filename such as `sound/rack.sculta` gives the mesh ID `sound/rack`.

```sh
python tools/studio/meshes.py tools/studio/meshes
cargo run --locked -p bulanci_core --bin arena_pack -- content ../build/arenas.pack
```

## Convert a community archive

Use Python 3.11 or newer. Point the importer at your local EAP files and choose a new output directory. You can omit either input directory. Each volume includes an editable source directory and a playable pack. `index.json` links the original filenames to map IDs and slugs.

```sh
cargo build --locked --release -p bulanci_core --bin arena_pack
cargo build --locked --release -p bulanci_client --example eap_art
python3 tools/map_builder/collection.py ../build/maps/herniarchiv/files ../orig \
  --data ../orig/bulanci.exe --bin-dir "${CARGO_TARGET_DIR:-target}/release" \
  --out ../build/rust/community-library
```

The importer exports and rebuilds every pack and checks the map files and pack hashes. Our test run used 760 archive files and 16 local EAPs. Fifteen byte-identical copies shared entries, leaving **761 editable maps across five volumes**. This verifies the source round trip. It does not certify every map's gameplay.

- The importer captures the startup scene and translates portals, mines, vampires and training opponents. Music and arbitrary scripted timers stay in Classic mode.
- Teams, objectives and materials are inferred. Inspect narrow passages and cover in Studio. Three maps needed a larger playfield to fit all starts and landings. In `eap_mylevel`, an obstacle covering the entire field is saved under `disabled_eap_obstacles` so spawning remains possible.

After editing a collection, rebuild it without decoding the EAPs again. Use [the import guide](community.md) for a single map, custom materials or smaller volumes.

```sh
python3 tools/map_builder/collection.py --repack ../build/rust/community-library \
  --bin-dir "${CARGO_TARGET_DIR:-target}/release" \
  --out ../build/rust/community-rebuilt
```

## Link cover, materials and animation

The Warehouse, Grove, Market and Castle templates read [part placements](layouts) from `<slug>.parts.json`. Each row pairs a profile tag with the minimum corner `[x, y, z]` in world units. [Profiles](layouts/profiles.json) define the size, material and optional mesh. For a new tag, add its [mass in grams](../../content/materials/object_mass_grams.json). Run `python3 tools/map_builder/build.py --author grove` to regenerate Grove after a template edit. Lamp settings and [preview cameras](layouts/previews.json) can change independently of cover.

- `solids` describe permanent geometry. `walkable` lists the solid indices for ramps and decks. A prop, brush or cutout can supply the visible geometry for a solid.
- Use one kind of owner per artwork entry. Link a mesh or brush to a `solid`, a breakable `part` or a `light` by index. A cutout can cover a group of `solids` or follow a `part`. Leave the link out for independent decoration.
- Give custom meshes distinct IDs across `meshes/` and `studio/props/`. A subdirectory such as `harbor/crate.obms` creates the ID `harbor/crate`. Changing capitalization alone causes a conflict on case-insensitive systems.
- `parts` describe destructible bounds, material, tag, health and mass in grams. A zero health value inherits surface toughness. The [surface profiles](../../content/materials/surfaces.json) give density in kg/m³, friction, restitution, penetration and absorption. For penetration, 100 is the baseline and zero blocks passage.
- In Studio, select a breakable and use **Linked mesh**, **Linked sprite** or **Linked clip** to edit its visible artwork. **Fallback** selects the model to use if that link is removed.
- A pack shares `materials/surfaces.json` across its maps. To change one material on one map, put its complete profile in that map's `surfaces` array. The compiler matches profiles by `material` and rejects duplicate entries in either table. Studio displays the combined list and saves only the profiles that differ from the pack. Restoring a profile's original values restores inheritance.
- `interactions.animations` uses frames of the form `[end_ms, left_px, top_px, [dx, dy, dz]]`. Offsets are in world units. The anchor is the bottom center of the image. A scale of 1000 means one world unit per pixel. `pauses_ms` supplies the sequence of idle times, with the match seed choosing the first.
- For ambient wildlife, `variants` lists the first frame of each take. Start with zero and give up to 16 takes. The opening loop follows source order so an artist can scrub it. Later loops shuffle whole takes using the match seed and loop number. Replays can seek directly to any pose.
- An animation's `cues` object names a sound `bank` and optional sample indices for `hit`, `broken` and `shot`. Its `markers` pair a zero-based frame number with a sample index. The nestling's marker `[10, 0]` plays the chirp once on entry to frame ten. Set `centered` for room-wide effects such as the crane. [The effect catalog](../../content/cues.json) labels the supplied samples in Studio.
- Each pipe has its own `cues` for `hit` at entry and `shot` at exit. When multiple inlets feed one outlet, the match keeps the inlet ID until delivery. Each player hears their own intake and nearby visible exits. A full observer can follow the whole route.
- A part can have an intact animation and a second track with `on_break`. For staged damage, `stages` gives the cumulative damage required for each intact frame, starting at zero. Breaking the part plays the remaining frames once. `hold_last` leaves the final frame visible.
- `interactions.sentries` link a target part, optional shield and firing lanes. Their clocks use 60 ticks per second. A clip's `trigger` is the pair of sentry and lane indices. Both are zero based. [Eight Bit](../../content/maps/retail_eight_bit.json) shows a guard behind a two-hit screen and the damage stages for its wireframe walls.
- A sentry normally finishes a shot even if the player leaves its firing lane. Set `retreat_if_empty` to skip straight to the retraction animation when nobody is in sight at the end of the windup. The second tick in `exposure` marks the first frame of retraction.
- A player standing in any of a guard's `exclusions` keeps it in cover. Each zone has a `min` and `max` corner in world units. In Studio, select the guard, choose **Add zone** and drag the two mint-green corners. **If flanked** enables `crossfire_lockout` so the guard stays hidden while two or more lanes are occupied. These checks happen before the windup begins.

## Run the checks

The GPU checks compare editor and live output, test front and rear speaker visibility and measure each animation's contribution to the rendered frame.

```sh
python3 -m unittest discover -s tools/map_builder
cargo test --locked -p bulanci_core --lib -- arena::interactions:: arena::map::tests:: arena::content::tests::
cargo test --locked -p bulanci_client --lib -- \
  packed_arena_gallery speaker_cabinet_backs every_landmark_track \
  --include-ignored --test-threads=1
```
