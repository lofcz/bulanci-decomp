# Tune movement and weapons

Arena packs can replace [weapons.json](../content/weapons.json), [movement.json](../content/movement.json), or both. Each supplied file replaces the whole stock file. The same tuning applies to every arena in the pack. Classic play is separate.

From `open_bulanci`, copy the defaults into a new directory.

```sh
mkdir tuning
cp content/weapons.json content/movement.json tuning/
```

For a visible test, set `machine_gun.gun.recoil` to `[0, -150, 100]`, `machine_gun.fire_ticks` to `4` and `aim.burst_spread` to `0`. Stand still and aim to the right. The first shot goes straight, the second climbs and the third drops below the aim line. The gold sight marker shows the center of the next shot. Pause to let the burst recover.

```sh
cargo run --locked -p bulanci_core --bin arena_pack -- tuning tuning.pack
cargo run --locked -p bulanci_core --bin arena_pack -- --inspect tuning.pack
cargo run --locked -p bulanci_client --bin bulanci_client -- --data ../orig/bulanci.exe --mute --arena tdm --map castle --pack tuning.pack --record test.obr
cargo run --locked -p bulanci_client --bin bulanci_client -- --data ../orig/bulanci.exe --mute --headless --pack tuning.pack --verify-replay test.obr
```

The compiler checks tuning before writing the pack. The game checks again when loading it. Keep the pack with the recording and use the same pack on the server and each client. Changing any packed file changes the match identity.

## Units

| Field | Meaning |
| --- | --- |
| `*_ticks` | 60 simulation ticks per second. A fire interval of 4 allows 15 shots per second. |
| `*_speed`, `max_knockback`, `max_lift` | Subpixels per tick. 256 subpixels equal one world pixel. A run speed of 1024 covers 240 pixels per second. |
| `*_acceleration`, `gravity` | Subpixels per tick squared. Gravity must be even because each tick uses two half steps. |
| `jump_speed`, `running_jump_speed` | Initial upward speeds. The running bonus requires a full-speed takeoff. |
| `gun.recoil` | Signed lateral offsets per 1,000 pixels of range, one per shot. The final value repeats during sustained fire. An empty pattern disables recoil and burst spread for that gun. |
| `gun.spread`, `gun.scoped` | Random spread in the same units. Running and airborne penalties add to standing spread. The sniper has a second profile while scoped. |
| `aim.movement_start_percent`, `aim.movement_full_percent` | Start and end of the running penalty as percentages of run speed. The first must be lower than the second. |
| `pellet_spread` | Lateral speed of the outermost shotgun pellets, in subpixels per tick. |
| `gun.damage` | Hit points per projectile. Moving bullets allow 1–64 and the sniper allows 1–1,000. |
| `gun.penetration` | Power available to pass through a material. Zero stops the round on contact. |
| `blast.radius`, `blast.damage` | Radius in world pixels and damage at the center in hit points. |
