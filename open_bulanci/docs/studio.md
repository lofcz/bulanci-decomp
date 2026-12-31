# Map Studio

Open **Studio** in the desktop [arena lobby](arenas.md) or start the client with a map and a working folder.

```sh
bulanci_client --editor Maps --map mill
bulanci_client --editor Maps/harbor.json
```

Studio opens the saved JSON if it exists. Otherwise it starts with the selected map from the mounted pack. Use **Ctrl+O** to search local files and pack templates by name, slug or map number such as `#10`. **Ctrl+N** creates a blank arena with playable markers. Use **Ctrl+Shift+S** and enter a new filename such as `harbor` to make an independent copy. **Ctrl+S** saves the editable JSON.

## Build a level

| Task | Controls |
| --- | --- |
| Move the camera | Hold Space and drag to pan. Hold Alt and drag to orbit. Zoom with the wheel. |
| Check a floor | **P** toggles overhead view. **Page Up** and **Page Down** change the active floor. **L** toggles slicing. **V** shows walkable regions. |
| Place objects | Choose a tool on the left. Click to place or drag out a footprint. Hold Shift to repeat. **G** shows the grid and **N** changes the snap interval. |
| Select and move | Click again to cycle overlaps. Shift-click or drag over empty space to select a group. Drag to move, Ctrl-drag to lift, or use the arrow keys with Shift for elevation. |
| Find and inspect | **Ctrl+F** searches the scene. **Tab** cycles search filters for objects, models and images. **F** frames a selection. **Home** fits the map. |
| Revise | **Ctrl+D** duplicates. **Delete** removes. **Ctrl+Z** undoes and **Ctrl+Y** redoes. **F1** lists shortcuts. |

In **Assets**, pick models and images from the active pack. Attach collision to scenery with a solid or a breakable part. Give each part a tag and material. Editing a material profile affects every object on the map using that material. Higher penetration lets shots travel farther through it. Enter zero for a part’s mass or health to use the calculated value marked **A**.

Open **Logic** with **I** to place spawns, objectives, mines, zones, portals and other interactions. Drag the handles of a selected path to adjust its ends. Use **K** to play or pause a preview, **J** to rewind and `[` or `]` to step one tick at a time. Press **Tab** outside a dialog for a clean view.

## Test cover and routes

**T** tests one bullet or shotgun pellet against map geometry. Drag from the firing point to the target. Each end uses its own surface height. Hold Ctrl to use the active floor under a bridge. Switch weapons or adjust either height to compare remaining damage. **Preview impact** shows breakage. Click an impact to inspect that object, edit it and press **T** to retest the same line.

**R** builds routes for your draft. Select a spawn first to use it as A, then click the destination B or drag a new line. Click an endpoint name to change marker type and use its arrows to cycle markers. **Blue** and **Red** show paths from that team’s spawns. **See B** counts reachable spawns that can see B while all cover is intact.

Choose **Run bot** to test movement for up to 60 seconds. The blue line follows the navigation mesh. The green and gold line records where the bot actually went, including any shortcuts. **Nav** and **Bot** compare those distances in map units. Teleport jumps are excluded from the bot’s distance.

**Follow** tracks the bot. Drag across the elevation graph to inspect jumps, landings, hazards and broken cover. Gold segments mark time in the air and blue dots mark portal exits. Hold **Shift** with `[` or `]` to jump between events. Use **F** to frame the run and **Esc** to return to editing.

## Play and export

Use **Locate issue** to inspect a blocked marker or disconnected floor. You can save the draft while correcting errors. Clear the selection and choose **Mode** in **Inspect**, then press **F5** to play the current draft. Press **Esc** and choose **Leave match** to return to Studio.

- **Ctrl+B** builds a playable `.pack` beside the map source, including unsaved edits.
- **Ctrl+Shift+B** combines the draft with other JSON maps in the same folder. Use the arrows and Space to select maps, **Ctrl+A** for all valid entries and Shift with the arrows to reorder. Press **Tab** to name the pack, then **Ctrl+B** to build. If the file exists, confirm with **Replace pack**.

The output includes the mounted pack’s content. Matching map slugs update those entries and new maps are appended. Building leaves JSON files unchanged. Save any edits you want to keep. To verify a new map and reopen it in a fresh session, run

```sh
bulanci_client --pack Maps/harbor.pack --arena tdm --map harbor
bulanci_client --pack Maps/harbor.pack --editor Review --map harbor
```
