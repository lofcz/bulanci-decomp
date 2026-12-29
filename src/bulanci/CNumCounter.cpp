#include "CNumCounter.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include <math.h>

// !FUNC 0x0047c290 BEGIN
ClassRegEntry numCounterClass(0x7f5, &DAT_004b3bac,
    CNumCounter::CreateObject);
// !FUNC 0x0047c290 END

// !FUNC 0x0047e490 BEGIN
// Compiler-generated cleanup for numCounterClass.
// !FUNC 0x0047e490 END

// !FUNC 0x0047c2c0 BEGIN
CDSInterfaceLink numCounterUpdated(&numCounterClass, &DAT_004b7c40,
    CastClassInterface<CNumCounter, IDSUpdated>);
// !FUNC 0x0047c2c0 END

// !FUNC 0x0047e4a0 BEGIN
// Compiler-generated cleanup for numCounterUpdated.
// !FUNC 0x0047e4a0 END

// !FUNC 0x00427020 BEGIN
/* 427020-427092 00072 */
void CNumCounter::UpdateDigit(int digit, bool* changed) {
    if (target[digit] == current[digit])
        return;
    if (increasing) {
        if (++current[digit] >= images[0]->dimensions.y)
            current[digit] = 0;
    } else {
        if (--current[digit] < 0)
            current[digit] = images[0]->dimensions.y - 1;
    }
    // OnTimer passes the same flag to all three digits.
    *changed = true;
}
// !FUNC 0x00427020 END

// !FUNC 0x004270a0 BEGIN
/* 4270A0-4270F3 00053 */
void CNumCounter::OnTimer(uint) {
    bool changed = false;
    UpdateDigit(0, &changed);
    UpdateDigit(1, &changed);
    UpdateDigit(2, &changed);
    if (!changed)
        Scheduler_SuspendSlot(0);
    else
        Invalidate(0, false);
}
// !FUNC 0x004270a0 END

// !FUNC 0x00427100 BEGIN
void CNumCounter::SetValue(int number, bool animate) {
    increasing = abs(number) > abs(value);
    value = number;
    if (number > 999 || number < -999)
        number %= 1000;
    if (number < 0)
        number = -number;
    int height = images[1]->dimensions.y;
    target[0] = number / 100;
    number -= target[0] * 100;
    target[1] = number / 10;
    number -= target[1] * 10;
    target[2] = number;
    target[0] *= height;
    target[1] *= height;
    target[2] *= height;
    if (!animate) {
        current[0] = target[0];
        current[1] = target[1];
        current[2] = target[2];
    } else if (target[0] != current[0] || target[1] != current[1] || target[2] != current[2]) {
        Scheduler_ResumeSlot(0, -1);
    }
}
// !FUNC 0x00427100 END

// !FUNC 0x00427340 BEGIN
/* 427340-4273D4 00094 */
CNumCounter::CNumCounter() {}
// !FUNC 0x00427340 END

// !FUNC 0x004273e0 BEGIN
/* 4273E0-4273E6 00006 */
ClassRegEntry* CNumCounter::GetObjectClassTable() {
    return &numCounterClass;
}
// !FUNC 0x004273e0 END

// !FUNC 0x004273f0 BEGIN
// !FUNC 0x004273f0 END

// !FUNC 0x00427400 BEGIN
// !FUNC 0x00427400 END

// !FUNC 0x00427410 BEGIN
// !FUNC 0x00427410 END

// !FUNC 0x00427420 BEGIN
// !FUNC 0x00427420 END

// !FUNC 0x00427430 BEGIN
// !FUNC 0x00427430 END

// !FUNC 0x00427740 BEGIN
/* 427740-4278BD 0017D */
void CNumCounter::Render() {
    const IDSImage::Point& size = images[1]->dimensions;
    CDSRect dest(screenBounds.left, screenBounds.top, 0, 0);
    dest.SetSize(size);
    IDSImage* buffer = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    for (int i = 0; i < 3; ++i) {
        int offset = current[i];
        // Move the digit-sized window to its row on the scrolling strip.
        CDSRect source(dest.left, dest.top, dest.right, dest.bottom);
        source.BottomRight().Set(source.right - source.left, source.bottom - source.top + offset);
        source.TopLeft().Set(0, offset);
        buffer->BlitDispatch(&dest, images[0], &source, 0);
        int overflow = source.bottom - images[0]->dimensions.y;
        if (overflow > 0) {
            CDSRect tail(dest.left, dest.top, dest.right, dest.bottom);
            tail.top += size.y - overflow;
            CDSRect head(0, 0, tail.right - tail.left, tail.bottom - tail.top);
            buffer->BlitDispatch(&tail, images[0], &head, 0);
        }
        if (value < 0)
            buffer->FillRect(&dest, 0xff0000, 0xaf0000);
        buffer->BlitDispatch(&dest, images[1], 0, 0);
        dest.Offset(size.x + 2, 0);
    }
}
// !FUNC 0x00427740 END

// !FUNC 0x00427a80 BEGIN
void* CNumCounter::CreateObject() {
    return new CNumCounter;
}
// !FUNC 0x00427a80 END

// !FUNC 0x00427af0 BEGIN
// !FUNC 0x00427af0 END

static uint counterImages[] = {0x10076, 0x10021};

// !FUNC 0x00427f70 BEGIN
CNumCounter::CNumCounter(int x, int y, int initialValue) {
    CDSApp::ResourceProvider* catalog = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    for (int i = 0; i < 2; ++i) {
        CDSObject* object = catalog->GetResource(counterImages[i], 0);
        if (images[i].image)
            images[i].image->Release();
        if (object)
            images[i].image = static_cast<IDSImage*>(object->CheckedCast(DAT_004b8268.id));
    }
    value = 0;
    current[0] = current[1] = current[2] = 0;
    target[0] = target[1] = target[2] = 0;
    bounds.SetOrigin(x, y);
    bounds.SetCorner(bounds.left + images[0]->dimensions.x * 3 + 4, bounds.top + images[1]->dimensions.y);
    Scheduler_RegisterEventSlot(0, 100, EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
    increasing = true;
    SetValue(initialValue, false);
}
// !FUNC 0x00427f70 END

