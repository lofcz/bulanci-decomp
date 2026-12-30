# Script dispatch tables

[CDSScript](../../src/bulanci/CDSScript.cpp) installs 45 handlers in each script.
The script class selects the remaining entries. The byte after 44 can create
an animation in a level or a label on a dialog page.

| Class | Common table | Extension table | Opcode range |
|---|---|---|---|
| [CLevelScript](../../src/bulanci/CLevelScript.cpp) | `0x4b0118` | `0x4af018` | 0–102 |
| [CHelpScript](../../src/bulanci/CHelpScript.cpp) | `0x4b0118` | `0x4af2fc` | 0–52 |
| [CHistoryScript](../../src/bulanci/CHistoryScript.cpp) | `0x4b0118` | `0x4af7ac` | 0–52 |

The table locations are the same in both releases. The addresses below are
the actual 32-bit handler pointers in each image at the preferred base
`0x400000`. The [unpacker](../../tools/bulanci_unpack/README.md#level-exports)
uses the C++ handler names and distinguishes the three script classes.

## Reading an instruction

`ReadSubExpr` reads one byte, indexes the installed table and calls that handler
with the script. Unless marked otherwise, each operand below is itself an
expression. Expressions run in order, even where the handler discards a result.
`u8`, `i32` and `utf16z` mark inline bytes, little-endian 32-bit words and
zero-terminated UTF-16LE text. A subscript in brackets repeats the operand.
Program offsets count bytes from the start of the bytecode.

A function starts with its local count. Arguments follow the locals in the
current frame. `GetArg` indexes the argument portion directly. The export
table is a separate array of function offsets. A level uses index 0 for
`Describe(language)`, whereas both page classes use it for `BuildPage(language)`.
The Czech releases pass 1 and English Combat Pillows 1.4 passes 2 at all three
call sites.

## Base instructions

| Byte | Operation and operands in read order | 1.80 | 1.82 |
|---:|---|---|---|
| 0 | `IntConst(value:i32)` | `0x438490` | `0x4384d0` |
| 1 | `Rand(lower, upper)` | `0x438cb0` | `0x438cf0` |
| 2 | `GetGlobalVar(index:u8)` | `0x4384a0` | `0x4384e0` |
| 3 | `GetLocalVar(index:u8)` | `0x438520` | `0x438560` |
| 4 | `Add(a, b)` | `0x438cf0` | `0x438d30` |
| 5 | `Sub(a, b)` | `0x438d10` | `0x438d50` |
| 6 | `Mul(a, b)` | `0x438d30` | `0x438d70` |
| 7 | `Div(a, b)` | `0x438d50` | `0x438d90` |
| 8 | `Clamp(upper, lower, value)` | `0x438d70` | `0x438db0` |
| 9 | `Min(a, b)` | `0x438da0` | `0x438de0` |
| 10 | `Max(a, b)` | `0x438dc0` | `0x438e00` |
| 11 | `SetGlobalVar(index:u8, value)` | `0x4384e0` | `0x438520` |
| 12 | `SetLocalVar(index:u8, value)` | `0x438540` | `0x438580` |
| 13 | `Goto(target:i32)` | `0x438510` | `0x438550` |
| 14 | `Call(target:i32, count:u8, args[count])` | `0x438de0` | `0x438e20` |
| 15 | `ArgCount()` | `0x4382c0` | `0x438300` |
| 16 | `GetArg(index)` | `0x438590` | `0x4385d0` |
| 17 | `Return(value)` | `0x438570` | `0x4385b0` |
| 18 | `IfEqual(lhs, rhs, target:i32)` | `0x4385b0` | `0x4385f0` |
| 19 | `IfLess(lhs, rhs, target:i32)` | `0x4385f0` | `0x438630` |
| 20 | `IfGreater(lhs, rhs, target:i32)` | `0x438630` | `0x438670` |
| 21 | `IfLessEqual(lhs, rhs, target:i32)` | `0x438670` | `0x4386b0` |
| 22 | `IfGreaterEqual(lhs, rhs, target:i32)` | `0x4386b0` | `0x4386f0` |
| 23 | `IfNotEqual(lhs, rhs, target:i32)` | `0x4386f0` | `0x438730` |
| 24 | `Switch(key, count:u8, (case:i32, target:i32)[count])` | `0x438730` | `0x438770` |
| 25 | `Select(key, count:u8, (case:i32, value:i32)[count])` | `0x438790` | `0x4387d0` |
| 26 | `StrDup(text)` | `0x4387e0` | `0x438820` |
| 27 | `StrConst(text:utf16z)` | `0x438830` | `0x438870` |
| 28 | `StrFree(text)` | `0x438850` | `0x438890` |
| 29 | `StrLen(text)` | `0x438870` | `0x4388b0` |
| 30 | `StrCharAt(text, index)` | `0x4388a0` | `0x4388e0` |
| 31 | `ShiftRight(value, bits)` | `0x4388c0` | `0x438900` |
| 32 | `ShiftLeft(value, bits)` | `0x4388e0` | `0x438920` |
| 33 | `And(a, b)` | `0x438900` | `0x438940` |
| 34 | `Or(a, b)` | `0x438920` | `0x438960` |
| 35 | `Not(value)` | `0x438940` | `0x438980` |
| 36 | `Negate(value)` | `0x438950` | `0x438990` |
| 37 | `StrmCreateMem(capacity, growthStep)` | `0x438960` | `0x4389a0` |
| 38 | `StrmDestroy(stream)` | `0x4389f0` | `0x438a30` |
| 39 | `StrmWrite(stream, value, bytes)` | `0x438a10` | `0x438a50` |
| 40 | `StrmRead(stream, bytes)` | `0x438a50` | `0x438a90` |
| 41 | `StrmSeek(stream, offset)` | `0x438a90` | `0x438ad0` |
| 42 | `StrmSetSize(stream, size)` | `0x438ac0` | `0x438b00` |
| 43 | `StrmGetPos(stream)` | `0x438af0` | `0x438b30` |
| 44 | `StrmGetSize(stream)` | `0x438b10` | `0x438b50` |

`Switch` jumps to the first matching target and returns its case index.
`Select` scans all pairs and returns the last matching value. Both return
−1 if no case matches. `ShiftRight` is unsigned. `Not` complements every bit.
`StrConst` points into the bytecode and `StrDup` allocates a separate copy.

## Level instructions

| Byte | Operation and operands in read order | 1.80 | 1.82 |
|---:|---|---|---|
| 45 | `CreateAnim(x, y, flags:u8, count:u8, tracks:i32[count])` | `0x41d6e0` | `0x41d6e0` |
| 46 | `CreateImage(x, y, imageId:i32)` | `0x41d820` | `0x41d820` |
| 47 | `CreateObstacle(left, top, right, bottom)` | `0x418800` | `0x4187f0` |
| 48 | `SetObstacleBounds(view, left, top, right, bottom)` | `0x4187a0` | `0x418790` |
| 49 | `SetOrderAxis(view, depthOffset)` | `0x41a470` | `0x41a460` |
| 50 | `InsertBulanci()` | `0x420610` | `0x420610` |
| 51 | `InsertView(view)` | `0x41a4a0` | `0x41a490` |
| 52 | `SetInsertMode(layer)` | `0x416ae0` | `0x416ad0` |
| 53 | `LoadPreface(imageId:i32)` | `0x41d8f0` | `0x41d8f0` |
| 54 | `SetMusic(musicId:i32, bankId:i32)` | `0x41bb00` | `0x41bb00` |
| 55 | `SetActive(view, active)` | `0x416ab0` | `0x416aa0` |
| 56 | `BindToSlot(view, slot)` | `0x418770` | `0x418760` |
| 57 | `ResortDepth(view)` | `0x4188b0` | `0x4188a0` |
| 58 | `SetPosition(view, x, y)` | `0x4188e0` | `0x4188d0` |
| 59 | `ShowView(view)` | `0x416b10` | `0x416b00` |
| 60 | `HideView(view)` | `0x416b30` | `0x416b20` |
| 61 | `EvaluateAndReturnFirst(first, second, third)` | `0x418920` | `0x418910` |
| 62 | `GetSlot(slot)` | `0x416b50` | `0x416b40` |
| 63 | `SetAnim(anim, track, flags)` | `0x416b70` | `0x416b60` |
| 64 | `PauseAnim(anim)` | `0x416bb0` | `0x416ba0` |
| 65 | `PlaySlotSound(sample, slot)` | `0x418950` | `0x418940` |
| 66 | `SetAnimStopFrame(anim, frame)` | `0x416bd0` | `0x416bc0` |
| 67 | `FireShot(x, y, direction, slot, flags)` | `0x41f610` | `0x41f610` |
| 68 | `RegisterTimer(index, delayMs, flags)` | `0x416c00` | `0x416bf0` |
| 69 | `ResumeTimer(index)` | `0x416c40` | `0x416c30` |
| 70 | `SuspendTimer(index)` | `0x416c70` | `0x416c60` |
| 71 | `ReleaseTimer(index)` | `0x416c90` | `0x416c80` |
| 72 | `SetTimerDelay(index, delayMs)` | `0x416cb0` | `0x416ca0` |
| 73 | `DefineSimpleTraceArea(zone, left, top, right, bottom)` | `0x41bb30` | `0x41bb30` |
| 74 | `IsServer()` | `0x416d30` | `0x416d20` |
| 75 | `StrmSend(stream)` | `0x416d50` | `0x416d40` |
| 76 | `SetCommStrm(stream)` | `0x416d70` | `0x416d60` |
| 77 | `IsNet()` | `0x416d90` | `0x416d80` |
| 78 | `SetOpacity(bitmap, opacity)` | `0x418980` | `0x418970` |
| 79 | `SetImageMask(bitmap, imageId:i32)` | `0x41d990` | `0x41d990` |
| 80 | `PlayAnim(anim, repeat)` | `0x416dc0` | `0x416db0` |
| 81 | `SetTimerData(index, data)` | `0x4189b0` | `0x4189a0` |
| 82 | `GetTimerData(index)` | `0x4189e0` | `0x4189d0` |
| 83 | `DefineTraceArea(zone, left, top, right, bottom, flags)` | `0x41bb80` | `0x41bb80` |
| 84 | `TeleportPlayer(slot)` | `0x41e3e0` | `0x41e3e0` |
| 85 | `TeleportPlayerTo(slot, x, y, allowOccupied)` | `0x41e430` | `0x41e430` |
| 86 | `RemoveView(view, release)` | `0x41a4d0` | `0x41a4c0` |
| 87 | `IsAnimationPlaying(view)` | `0x418a00` | `0x4189f0` |
| 88 | `SeekAnim(anim, frame)` | `0x416df0` | `0x416de0` |
| 89 | `NewCollection()` | `0x418a50` | `0x418a40` |
| 90 | `CollectionCount(collection)` | `0x418a90` | `0x418a80` |
| 91 | `CollectionResize(collection, size, release)` | `0x416e40` | `0x416e30` |
| 92 | `CollectionGet(collection, index)` | `0x418ab0` | `0x418aa0` |
| 93 | `CollectionSet(collection, index, item)` | `0x418ae0` | `0x418ad0` |
| 94 | `CollectionRemove(collection, index, count, release)` | `0x416e80` | `0x416e70` |
| 95 | `CollectionInsert(collection, index, item)` | `0x418b20` | `0x418b10` |
| 96 | `FreeObject(object)` | `0x416ee0` | `0x416ed0` |
| 97 | `GetResource(id:i32)` | `0x418b60` | `0x418b50` |
| 98 | `FireShotEx(x, y, direction, slot, flags, frames)` | `0x41f6a0` | `0x41f6a0` |
| 99 | `EnableFireThrough(view, enabled)` | `0x416f00` | `0x416ef0` |
| 100 | `InsertVampires()` | `0x420630` | `0x420630` |
| 101 | `InsertOpponent(color, hits, speedPercent, weapon)` | `0x41f730` | `0x41f730` |
| 102 | `CreateMine(x, y)` | `0x41da50` | `0x41da50` |

### Animations and sound

`CreateAnim` binds each resource as a video sequence and selects track 0
with the supplied playback flags. A single track can contain many frames.
`SetAnimStopFrame` sets the stopping point, while `SeekAnim` changes the
current frame. `PlaySlotSound` reads the sample first and uses the entity
slot to calculate pan. The two shot instructions share
[the same position, direction, slot and flags reader](../../src/bulanci/GameEntities.cpp).
`FireShotEx` also supplies a collection of frames.

### Timers and trace areas

The [timer methods](../../src/bulanci/IDSUpdated.cpp) keep a delay, a suspension
state and a user data word per slot. `SetTimerDelay` changes the interval.
`SetTimerData` and `GetTimerData` access the user data. When the slot fires,
`OnTimer` supplies its index to export 6.

Both trace area instructions read the zone ID before the rectangle and set
the script flag. The extended form accepts extra [flags](../../include/bulanci/CGaming.h).

| Bit value | Effect |
|---:|---|
| 1 | Dispatch enter and leave through script exports 7 and 8. |
| 2 | Include invisible actors. |
| 4 | Require the actor to fit entirely within the area. |
| 8 | Include opponents. |

[CGaming](../../src/bulanci/CGaming.cpp) uses player slots 0–3 directly.
For opponents the bit index is `9 + (127 - slot)`. The x86 variable shift
uses the low five bits of that index for the 32-bit occupancy mask.
The event dispatcher keeps the full index so it can recover the actor slot.
This distinction matters to ports because shifting a 32-bit C++ value by 32
or more is undefined.

| Actor | Slot range | Bit indices in slot order | Bits in the mask |
|---|---|---|---|
| Vampires | 32–35 | 104–101 | 8–5 |
| Scripted opponents | 36–39 | 100–97 | 4–1 |
| Training bots | 125–127 | 11–9 | 11–9 |

Slots 37, 38 and 39 can therefore share bits with players 3, 2 and 1
respectively. Offline training exercised the wrapped indices with player 0.
The possible multiplayer overlap remains untested.

## Help and history pages

The page scripts have separate label, text box and bitmap constructors.
They share [color, evaluation and opacity operations](../../src/bulanci/CHelpHistoryScript.cpp).
The linker folds both `AddChild` implementations to the same address.
The last instruction has a different layout in each class.

### Help

| Byte | Operation and operands in read order | 1.80 | 1.82 |
|---:|---|---|---|
| 45 | `CreateLabel(x, y, text, charSpacing, fontId:i32)` | `0x421940` | `0x421910` |
| 46 | `CreateTextBox(left, top, right, bottom, text, charSpacing, fontId:i32, options)` | `0x421a00` | `0x4219d0` |
| 47 | `CreateBitmapView(x, y, imageId:i32)` | `0x4221a0` | `0x422170` |
| 48 | `SetTextColors(text, count:u8, colors[count])` | `0x421750` | `0x421750` |
| 49 | `KeepFirst(first, second)` | `0x4215c0` | `0x4215c0` |
| 50 | `SetBitmapOpacity(bitmap, opacity)` | `0x422810` | `0x4227e0` |
| 51 | `AddChild(view)` | `0x4217e0` | `0x422810` |
| 52 | `CreateButton(x, y, caption, command)` | `0x421af0` | `0x421ac0` |

### History

| Byte | Operation and operands in read order | 1.80 | 1.82 |
|---:|---|---|---|
| 45 | `CreateLabel(x, y, text, charSpacing, fontId:i32)` | `0x422b00` | `0x422b00` |
| 46 | `CreateTextBox(left, top, right, bottom, text, charSpacing, fontId:i32, options)` | `0x422bc0` | `0x422bc0` |
| 47 | `CreateBitmapView(x, y, imageId:i32)` | `0x423530` | `0x423530` |
| 48 | `SetTextColors(text, count:u8, colors[count])` | `0x421750` | `0x421750` |
| 49 | `KeepFirst(first, second)` | `0x4215c0` | `0x4215c0` |
| 50 | `SetBitmapOpacity(bitmap, opacity)` | `0x422810` | `0x4227e0` |
| 51 | `AddChild(view)` | `0x4217e0` | `0x422810` |
| 52 | `CreateMovieView(x, y, fallbackImageId:i32, posterId, movieId)` | `0x423820` | `0x423820` |

Each label receives a string, character spacing and an inline font ID.
For a text box the script supplies four edges before the text and evaluates
options after the font ID. A movie view takes an inline fallback image ID
followed by expressions for its poster and movie. The three built-in history
pages create 15, 14 and 14 children respectively. The second and third pages
each contain two movie controls.
