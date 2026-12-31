# Import community levels

From `open_bulanci`, pass individual EAP files or a directory containing them. This example produces editable map sources, an independent pack, and a separate directory of reference frames.

```sh
python3 tools/map_builder/community.py ../orig \
  --data ../orig/bulanci.exe \
  --out ../build/community \
  --work ../build/community-checks \
  --pack ../build/community.pack
cargo run -p bulanci_core --bin arena_pack -- --inspect ../build/community.pack
cargo run -p bulanci_client --bin bulanci_client -- \
  --data ../orig/bulanci.exe --mute --pack ../build/community.pack \
  --editor ../build/community/maps/eap_pewnost.json
```

The importer uses Python's standard library and runs the Rust tools through Cargo. Use `--bin-dir` to point to a build containing `arena_pack` and `examples/eap_art`. The game data can be a supplied executable or a packaged `bulanci.dat`. Omit `--work` to discard the staging files or `--pack` to generate only sources.

The output directory contains map JSON and artwork under `maps/<slug>/`. Pass a fresh output directory to keep earlier edits. After editing, run the pack compiler on the directory.

```sh
cargo run -p bulanci_core --bin arena_pack -- --standalone ../build/community ../build/community.pack
cargo run -p bulanci_client --bin bulanci_client -- \
  --data ../orig/bulanci.exe --mute --pack ../build/community.pack \
  --arena tdm --map eap_tunel
```

## Build a collection

Use Python 3.11 or later and a fresh output directory for large collections. The importer accepts files and directories together.

```sh
cargo build --locked --release -p bulanci_core --bin arena_pack
cargo build --locked --release -p bulanci_client --example eap_art
python3 tools/map_builder/collection.py ../build/maps/herniarchiv/files ../orig \
  --bin-dir "${CARGO_TARGET_DIR:-target}/release" \
  --out ../build/rust/community-library
```

By default three workers convert up to 160 maps per volume. Adjust `--workers` and `--maps-per-pack` to fit the machine. Map IDs restart at zero in each volume and the format supports 255 maps per pack. The importer also splits a volume before its source textures exceed 224 MiB. Use `--work` to keep decoded layouts and reference frames between runs. The cache key includes the game data, decoder and EAP file hashes.

The importer exports each compiled pack, checks every map and texture against its source, then rebuilds the pack and compares SHA-256 digests. The verified collection includes `index.json` with volume hashes, map IDs, titles, slugs, original filenames, EAP hashes and conversion details. Byte-identical files share one entry. Different EAPs with identical startup scenes stay independently editable and link to each other through `same_scene_as`.

To update an existing collection after editing maps or changing shared assets, repack its source directories with the latest `arena_pack`. This preserves the original files and EAP references, refreshes the map counts and hashes, and repeats the export checks. Each map inherits the shared material profiles and keeps its own overrides. If the defaults changed since the last export, pass `--inherit-from path/to/previous/surfaces.json` to identify the inherited rows in older maps.

```sh
python3 tools/map_builder/collection.py --repack ../build/rust/community-library \
  --bin-dir "${CARGO_TARGET_DIR:-target}/release" \
  --out ../build/rust/community-rebuilt
```

To rebuild a single edited volume separately, run the pack compiler on its source directory.

```sh
cargo run -p bulanci_core --bin arena_pack -- \
  --standalone ../build/rust/community-library/volume-01 ../build/rust/edited.pack
```

## Conversion

The classic engine initializes each level with seed 1. The importer takes a snapshot after the startup events, using the game's own image decoder, masks, layer ordering and obstacle bounds. It keeps the untouched classic composition as `reference.png`. The converted atlas removes magenta corner mattes on opaque sprites and extends the nearest visible colors into the transparent border for texture filtering.

The importer records enemy settings before the classic engine chooses random colors and weapons. The editable `interactions` section holds those settings alongside planted mines, vampire spawns and portal routes. A null opponent color or weapon keeps the original random choice. Maps with vampires share one animated atlas per volume. Mine positions use the centers of the original contact rectangles, clamped to the playfield at its edges.

Portal triggers account for the original player hitbox. The importer runs each zone's entry callback across the classic random generator's range, recording unique destinations in selection order. A portal with empty `exits` is an arrival point only. The arena uses its own seeded selection during play. It checks each landing for obstacles and players.

To inspect the scripts without exporting artwork, pass `--encounters` to the decoder.

```sh
cargo run -p bulanci_client --example eap_art -- \
  --encounters ../build/rust/encounters ../orig/tunel.eap
```

Each input gets a numbered directory with `encounters.json`. The importer does not include music or run arbitrary classic scripts during arena matches. Custom timer callbacks and animated scenery tracks outside the supported interactions stay in the classic version.

The 800 × 515 playfield normally maps onto 1,792 × 1,408 world units. If the largest connected region cannot fit both teams, pickups and 100 landings, the importer enlarges the playfield and adjusts the camera zoom by the same factor. The default 55° camera preserves the painted perspective. Sprite placements reuse atlas tiles. Foreground roofs fade only near players. The importer clips overlapping walls into disjoint boxes and rounds their coordinates to world units. Invisible `clip` brushes preserve collision where a wall is already painted into the scene.

The classic map format does not supply arena materials or teams. The decoder marks a field as grass when most of the ground shows fine green texture. Other fields default to stone. This choice affects footsteps and how planted mines settle into the ground. Solid cover defaults to stone and low cover that allows shots through defaults to glass. In the decoded `layout.json` you can set `materials.ground`, `materials.wall` and `materials.low_cover` before converting a map. Adjust individual materials and heights in Studio to tune jumps and bullet penetration.

An obstacle covering the entire field prevents every original spawn. The importer warns and preserves such a record in `disabled_eap_obstacles` for review.

The engine samples 512 legal player placements. Team starts use those positions near opposite ends of the largest connected navigation region. The importer adds objectives, pickups and 100 distinct airborne landing points. Per-map `layout.json` in the work directory retains sampled positions, sprite placements and original collision rectangles.

## Verify the build

```sh
python3 -m unittest discover -s tools/map_builder
cargo test -p bulanci_client --example eap_art
BULANCI_CAPTURE_PACK="$PWD"/../build/community.pack \
BULANCI_CAPTURE_SCENERY="$PWD"/../build/community-gallery \
cargo test -p bulanci_client --lib -- \
  competition::world::geometry::tests_gpu::packed_arena_gallery \
  --exact --ignored --test-threads=1
```

The gallery uses a wgpu adapter and checks every map against its editor preview at the same camera. Compare those frames with `<map ID>/reference.png` under the work directory to inspect the projected artwork and lighting.
