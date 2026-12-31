# Map sources

Run these commands from `open_bulanci`. The client, server and editor read the same editable sources under [content/maps](../../content/maps). Map files name their own artwork and meshes. The Rust compiler bakes navigation, visibility and sound tables into the pack.

```sh
cargo run --locked -p bulanci_core --bin arena_pack -- content ../build/arenas.pack
cargo run --locked -p bulanci_core --bin arena_pack -- --inspect ../build/arenas.pack
cargo run --locked -p bulanci_client --bin bulanci_client -- --data ../orig/bulanci.exe --pack ../build/arenas.pack --map retail_steel_works --arena tdm --mute
```

See [Import community levels](community.md) to turn one or more EAP archives into editable maps and an independent arena pack.

## Restore the supplied artwork and layouts

The checked-in JSON files can be edited directly. The commands below regenerate art from a local game file and replace the selected map JSON from the Python layouts. Save hand edits before running them. `--check` verifies existing sources without writing them.

```sh
cargo run --locked -p bulanci_client --example retail_art -- ../orig/bulanci.exe
python3 tools/map_builder/build.py --author retail_steel_works
python3 tools/map_builder/build.py --check
```

Each retail map's `art.json` identifies the original resource IDs. The exporter writes the floor, a sprite sheet, optional animation sheets and their frame coordinates. [retail.py](retail.py) projects the 800 × 515 playfield onto 56 × 44 cells at 32 world units per cell. It offsets each vertex in Y by its height times the cotangent of the 55° camera pitch. This preserves the painted silhouette at the original camera angle while supporting depth and rotation.

The six competitive layouts use fixed cover, team starts, sites and 100 landing positions. They add playable elevation and breakable fixtures. Classic mode retains its original Luau layouts and random scenery placement.

## Link cover, materials and animation

- `solids` describe permanent geometry. `walkable` lists the solid indices for ramps and decks. A prop, brush or cutout can supply the visible geometry for a solid.
- `parts` describe destructible bounds, material, tag, health and mass in grams. A zero health value inherits surface toughness. The [surface profiles](../../content/materials/surfaces.json) give density in kg/m³, friction, restitution, penetration and absorption. For penetration, 100 is the baseline and zero blocks passage.
- A pack shares `materials/surfaces.json` across its maps. To change one material on one map, put its complete profile in that map's `surfaces` array. The compiler matches profiles by `material` and rejects duplicate entries in either table. Studio displays the combined list and saves only the profiles that differ from the pack. Restoring a profile's original values restores inheritance.
- `interactions.animations` uses frames of the form `[end_ms, left_px, top_px, [dx, dy, dz]]`. Offsets are in world units. The anchor is the bottom center of the image. A scale of 1000 means one world unit per pixel. `pauses_ms` supplies the sequence of idle times, with the match seed choosing the first.
- For ambient wildlife, `variants` lists the first frame of each take. Start with zero and give up to 16 takes. The opening loop follows source order so an artist can scrub it. Later loops shuffle whole takes using the match seed and loop number. Replays can seek directly to any pose.
- An animation's `cues` object names a sound `bank` and optional sample indices for `hit`, `broken` and `shot`. Its `markers` pair a zero-based frame number with a sample index. The nestling's marker `[10, 0]` plays the chirp once on entry to frame ten. Set `centered` for room-wide effects such as the crane. [The effect catalog](../../content/cues.json) labels the supplied samples in Studio.
- Each pipe has its own `cues` for `hit` at entry and `shot` at exit. When multiple inlets feed one outlet, the match keeps the inlet ID until delivery. Each player hears their own intake and nearby visible exits. A full observer can follow the whole route.
- A part can have an intact animation and a second track with `on_break`. For staged damage, `stages` gives the cumulative damage required for each intact frame, starting at zero. Breaking the part plays the remaining frames once. `hold_last` leaves the final frame visible.
- `interactions.sentries` link a target part, optional shield and firing lanes. Their clocks use 60 ticks per second. A clip's `trigger` is the pair of sentry and lane indices. Both are zero based. [Eight Bit](../../content/maps/retail_eight_bit.json) shows a guard behind a two-hit screen and the damage stages for its wireframe walls.
- A sentry normally finishes a shot even if the player leaves its firing lane. Set `retreat_if_empty` to skip straight to the retraction animation when nobody is in sight at the end of the windup. The second tick in `exposure` marks the first frame of retraction.

The GPU checks compare editor and live output and measure each track's contribution to the rendered frame.

```sh
cargo test --locked -p bulanci_core --lib -- arena::interactions:: arena::map::tests:: arena::content::tests::
cargo test --locked -p bulanci_client --lib -- packed_arena_gallery every_landmark_track --include-ignored --test-threads=1
```
