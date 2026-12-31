# Open Bulánci art studio

The Rust client reads prebuilt sprites, material textures and indexed scenery from `open_bulanci/assets/studio`. No Python, Sculta or inference service is required to play.

## Rebuild locally

Run from the repository root with Python 3.13 and Sculta 0.4.6. The baker finds `sculta` on PATH, via `SCULTA` or in the sibling OpenHades2 reference checkout.

```sh
studio=open_bulanci/tools/studio
python3 -m venv build/studio-tools
. build/studio-tools/bin/activate
python -m pip install -r "$studio/requirements.txt"
python "$studio/bake.py" --work build/studio-stage --out build/studio-art
diff -qr build/studio-art open_bulanci/assets/studio
python -m unittest discover -s "$studio"
```

Omit `--out` to update the shipped art. Omit `--work` to discard intermediate GLBs and Sculta previews. Use `--render-only` to regenerate the PNGs from existing skinned models without Sculta.

## Source art

The four views in `input/turn.png` follow the face, front and splash references. The accompanying Nano Banana 3 segmentation and depth passes guide cloth tint and small surface details. The mesh supplies camera-space normals at each pose and heading. The original scan passed through Pixal3D and Direct3D V3.1 on the configured mesh server. A closed surface fitted to the detailed scan is checked in as `input/cushion.glb`.

Sculta unwraps the parts and sets the joint hierarchy. The skin binder exports inverse bind matrices, blended weights, textures and animation clips. The sprite baker evaluates those clips before projection. Scenery uses the same Sculta and binding steps, then packs the rest pose as indexed triangles. The compiler retains the rigged scenery GLBs under `--work`.

## Add a map prop

Place a triangulated GLB or a Sculta script in an art directory. The relative path without the extension becomes the mesh ID. For example, `foundry/embers.sculta` is available as `foundry/embers` in the map editor and in a map's `scenery` array. The compiler scans subdirectories and rejects duplicate IDs. No Rust registration is required.

To rebuild the included example and pack the maps, run these commands from the repository root.

```sh
studio=open_bulanci/tools/studio
python "$studio/meshes.py" "$studio/meshes"
cd open_bulanci
cargo run -p bulanci_core --bin arena_pack -- content ../build/arenas.pack
cargo run -p bulanci_core --bin arena_pack -- --inspect ../build/arenas.pack
cargo run -p bulanci_client --bin bulanci_client -- --data ../orig/bulanci.exe --pack ../build/arenas.pack --map retail_steel_works --arena tdm --mute
```

For a separate project, use `--out my_level/meshes`, place map JSON in `my_level/maps`, and pass `my_level` to `arena_pack`. To inspect or place the models, launch the client with `--pack FILE --editor`. Sculta previews and rigged GLBs go under `build/rust/tmp/studio/meshes` by default. Change this with `--work` to a directory outside the sources.

A placement from Steel Works is shown below.

```json
{
  "mesh": "foundry/embers",
  "origin": [1648, 560, 116],
  "size": [50, 50, 54],
  "yaw": 0.23,
  "light": 0,
  "replace": true
}
```

`origin` is a world position. `size` multiplies each local axis, and `yaw` rotates the result around Z in radians. A `solid` or `light` index attaches the placement to an editor object. Add `replace` to hide its stock geometry. A `part` index replaces the corresponding destructible and hides the mesh on break. To fit a mesh to the full destructible box automatically, set the part's own `mesh` field instead.

An optional `embers.mesh.json` beside the source can override materials by name.

```json
{
  "materials": {
    "Spark": { "surface": "Spark" }
  }
}
```

`Window` darkens when the linked light goes out. `Spark` moves in the hot air and disappears. `Paint` is the default. Set `color` to three bytes to override the base color or `tint` to true to multiply it by the placement tint. Top-level `pivot` accepts `source`, `center` or `bottom_center`. `scale` accepts one positive number or three axis factors.

For hanging fabric, set the material to `{"surface":"Breeze","wind":[20,77]}`. The first height marks the free edge and the second pins the cloth. Motion falls off linearly between them. The heights use source units before `pivot` and `scale`. Reverse the heights for a plant fixed at the base. This surface uses the tint channel for motion weights, so leave `tint` off.

The importer reads the active GLB scene, applies bind transforms and converts glTF coordinates to world coordinates as (X, −Z, Y). It samples embedded base color textures at the vertices and preserves UVs for the game's material shaders. Use atlas cutouts with indexed UV geometry for finely painted surfaces. For procedural models, add zero-argument functions returning `-> Prop` in `sculpts/*.py`, then use `bake.py`.

## Generate a new candidate

The following commands are optional. The first three use the configured OpenRL client and make one Google image request each. Add `--preview` to inspect the prompt without submitting it. Review each pass before continuing. The last command requires ImageMagick, SSH access and the existing multiview worker on `mlserver`.

```sh
candidate=build/studio-candidate
python "$studio/concept.py" turn "$candidate"
python "$studio/concept.py" parts "$candidate"
python "$studio/concept.py" depth "$candidate"
python "$studio/reconstruct.py" "$candidate/turn.png" "$candidate"
python "$studio/bake.py" --inputs "$candidate" --out build/studio-trial
```

Live inference can vary. Check the four silhouettes, face registration and grip placement before replacing the local inputs.

## Runtime layout

`atlas.json` records row names, scale, facing order, both hand sockets and the flag pedestal ring. Each row has eight 256 px cells baked at twice the reference scale for close cameras. Headings start at east and advance clockwise. Feet are at (128, 192). Standalone projectiles are centered at (128, 128). The client trims the transparent space for upload and uses the same placement for color, normals and depth. Held items use the idle right hand as their origin in each column. The client aligns that origin with the near glove for each motion and places the flagpole base at the projected center of the ring.

| Pass | RGB | Alpha |
| --- | --- | --- |
| Base | Shaded color | Coverage |
| Normals | Right, up, toward camera | Coverage |
| Depth | Relative depth, cloth tint, metal | Coverage |
| Regions | Cloth tint, metal, remaining material | Coverage |

An OBMS mesh starts with the four bytes `OBMS`, then two little-endian u32 counts for vertices and indices. Each vertex packs position, normal and UV as eight f32 values, four color bytes and a u32 material index. A zero color alpha selects the instance tint. Indices are little-endian u32 values. World coordinates use X right, Y down the map and Z up.

The material atlas contains twenty 256 px tiles in four rows. The first ten match the engine materials. The third row contains three mushroom caps, stem fibers and mossy flagstones. The fourth contains a quilt, a woven runner, two types of masonry and scalloped roof tiles. The prop format reserves surface 10 for solid paint, so surfaces 11 through 20 refer to the last two rows. Cap UVs follow the dome and stem UVs wrap around the stalk. Paving uses world coordinates across changes in slope.
