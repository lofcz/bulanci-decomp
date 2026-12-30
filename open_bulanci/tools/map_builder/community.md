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

## Conversion

The classic engine initializes each level with seed 1. The importer takes a snapshot after the startup events, using the game's own image decoder, masks, layer ordering and obstacle bounds. It copies visual assets only. Scripted events and animation playback after initialization stay in the classic version.

The 800 × 515 playfield maps onto 1,792 × 1,408 world units. The default 55° camera preserves the painted perspective. Sprite placements reuse atlas tiles. Foreground roofs fade only near players. The importer clips overlapping walls into disjoint boxes and rounds their coordinates to world units. Invisible `clip` brushes preserve collision where a wall is already painted into the scene.

The classic map format does not supply arena materials or teams. The importer uses stone for solid cover and low glass barriers for obstacles the classic engine lets players shoot through. Set the materials and heights in Studio for the intended jump, firing and penetration behavior. An obstacle covering the entire field prevents every original spawn. The importer warns and preserves such a record in `disabled_eap_obstacles` for review.

The engine samples 512 legal player placements. Team starts use those positions near opposite ends of the largest connected navigation region. The importer adds objectives, pickups and 100 distinct airborne landing points. Per-map `layout.json` in the work directory retains sampled positions, sprite placements and original collision rectangles.

## Verify the build

```sh
python3 -m unittest discover -s tools/map_builder
BULANCI_CAPTURE_PACK="$PWD"/../build/community.pack \
BULANCI_CAPTURE_SCENERY="$PWD"/../build/community-gallery \
cargo test -p bulanci_client --lib -- \
  competition::world::geometry::tests_gpu::packed_arena_gallery \
  --exact --ignored --test-threads=1
```

The gallery uses a wgpu adapter and checks every map against its editor preview at the same camera. Compare those frames with `<map ID>/reference.png` under the work directory to inspect the projected artwork and lighting.
