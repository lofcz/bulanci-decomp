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

`atlas.json` records row names, scale, facing order, both hand sockets and the flag pedestal ring. Each row has eight 128 px cells. Headings start at east and advance clockwise. Feet are at (64, 96). Standalone projectiles are centered at (64, 64). Held items use the idle right hand as their origin in each column. The client aligns that origin with the near glove for each motion and places the flagpole base at the projected center of the ring.

| Pass | RGB | Alpha |
| --- | --- | --- |
| Base | Shaded color | Coverage |
| Normals | Right, up, toward camera | Coverage |
| Depth | Relative depth, cloth tint, metal | Coverage |
| Regions | Cloth tint, metal, remaining material | Coverage |

An OBMS mesh starts with the four bytes `OBMS`, then two little-endian u32 counts for vertices and indices. Each vertex packs position, normal and UV as eight f32 values, four color bytes and a u32 material index. A zero color alpha selects the instance tint. Indices are little-endian u32 values. World coordinates use X right, Y down the map and Z up.

The material atlas contains twenty 256 px tiles in four rows. The first ten match the engine materials. The third row contains three mushroom caps, stem fibers and mossy flagstones. The fourth contains a quilt, a woven runner, two types of masonry and scalloped roof tiles. The prop format reserves surface 10 for solid paint, so surfaces 11 through 20 refer to the last two rows. Cap UVs follow the dome and stem UVs wrap around the stalk. Paving uses world coordinates across changes in slope.
