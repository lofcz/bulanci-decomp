# Startup splash screen (Advertising)

The v1.80 startup splash displays the 800 × 600 Bulánci title image for
up to four seconds. A mouse press or an unhandled key such as Space skips
it. The original JPEG is resource `0x1013A` in the master pack.

## 1. Overview and Lifecycle

[`CBulanci::OnCommand`](../../src/bulanci/CBulanci.cpp) at `0x00402490`
handles `GameEvent::ShowSplash` (`0xF7`). It creates a `CAdvertising` on
the stack, calls `LoadSplashImage(0x1013A, 4000)` and runs the window
modally. After the window closes, its destructor at `0x00401A10` releases
the child views. The application then queues `GameEvent::ShowMenu`
(`0xCC`) with arguments `0` and `true`. The value `0x100` identifies the
command event category. There is no additional 256 ms delay.

## 2. Object Layout and Multiple Inheritance

[`CAdvertising`](../../include/bulanci/CAdvertising.h) derives from
`CWindow` and `IDSUpdated`. The object occupies `0x90` bytes.

### Base Class Offsets & VTables

| Offset | Base Class / Interface | VTable Address | Purpose |
|--------|------------------------|----------------|---------|
| `+0x00` | `CWindow` | `0x0048181c` | Primary view |
| `+0x04` | `IDSStreamable` | `0x004817fc` | Streaming |
| `+0x10` | `IDSEventHandler` | `0x004817e4` | Event dispatch |
| `+0x18` | `IDSUserData` | `0x004817d0` | User data |
| `+0x70` | `IDSUpdated` | `0x004817b8` | Timer registration and callback |

The [layout evidence](../engine/struct_recovery/CAdvertising.md) relates
the unused pointer at `+0x88` to the animated Centrum.cz splash in v1.00.
The v1.80 constructor clears `dismissBlocked` at `+0x8C`.

### Key Virtual Function Overrides (Primary VTable `0x0048181c`)

| Slot | Address | Function |
|---|---|---|
| 0 | `0x0040E710` | `GetObjectClassTable()` returns the class record at `0x004B36CC` for class ID `0x814`. |
| 1 | `0x0040FB70` | The scalar deleting destructor frees the object if bit zero is set. |
| 19 | `0x0040B4D0` | `OnMouseDown(const IDSImage::Point*, ushort)` |
| 22 | `0x0040B500` | `OnKeyDown(uchar, bool)` |

## 3. Subsystem Functions

### 3.1 `CAdvertising::CAdvertising` (`0x0040e5f0`)

The [constructor](../../src/bulanci/CAdvertising.cpp) creates an 800 × 600
window and adds a full-screen [`CBlackView`](../../src/bulanci/CBlackView.cpp).
Its render call passes color zero to `FillRect`. The value `0x00FFFFFF`
at offset `+0x68` of the backdrop is `CDSRasterBlit::FullOpacity`, so the
backdrop is solid black. The splash sets the `KeyDown`, `MouseDown` and
`Command` bits (`0x111`) in the event mask at `+0x14`.

### 3.2 `CAdvertising::LoadSplashImage` (`0x0040fe30`)

The loader obtains a `CDSImage::RasterRef` from the application resource
bank and creates a `CDSBitmap` at `((800 - width) / 2, (600 - height) / 2)`.
The title image fills the window, so its origin is `(0, 0)`. The window
adds the bitmap to its child list and calls `ArmDismissTimer(4000)`.
The local reference releases its hold on the image when the loader returns.

### 3.3 `CAdvertising::ArmDismissTimer` (`0x0040aca0`)

`RegisterEventSlot` sets up slot zero on the `IDSUpdated` base with the
requested delay and `EventSlot::Periodic` (`TrackTime | Repeat`, value 6).

### 3.4 `CAdvertising::OnTimer` (`0x0040b4b0`)

The callback calls `Dismiss()` and then `SuspendSlot(0)`. Suspending the
periodic slot prevents another dismissal while the command is pending.

### 3.5 `CAdvertising::Dismiss` (`0x0040acc0`)

`Dismiss()` posts `CDSEventRecord::Cancel` (`0x8003`) to the splash window
as a command and returns `true`. Processing that command ends the modal loop.

### 3.6 `CAdvertising::OnMouseDown` (`0x0040b4d0`)

The handler calls `CDSView::OnMouseDown` with the point and button flags.
It then calls `Dismiss()` if `dismissBlocked` is clear.

### 3.7 `CAdvertising::OnKeyDown` (`0x0040b500`)

[`CWindow::OnKeyDown`](../../src/bulanci/CWindow.cpp) has first refusal.
For example, Tab moves focus, Escape posts Cancel and Enter without Ctrl
can broadcast the default action. If the base handler consumes the key,
the splash returns `true`. Otherwise it returns `false` when dismissal is
blocked and calls `Dismiss()` when it is allowed.
