#include "CNumCounter.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include <math.h>

ClassRegEntry numCounterClass(CNumCounter::ClassId, &viewClass, CNumCounter::CreateObject);

CDSInterfaceLink numCounterUpdated(&numCounterClass, &updatedInterface,
    CastClassInterface<CNumCounter, IDSUpdated>);

void CNumCounter::UpdateDigit(int digit, bool* changed) {
    if (targetOffsets[digit] == offsets[digit])
        return;
    if (increasing) {
        if (++offsets[digit] >= images[DigitStrip]->dimensions.y)
            offsets[digit] = 0;
    } else {
        if (--offsets[digit] < 0)
            offsets[digit] = images[DigitStrip]->dimensions.y - 1;
    }
    *changed = true;
}

void CNumCounter::OnTimer(uint) {
    bool changed = false;
    UpdateDigit(Hundreds, &changed);
    UpdateDigit(Tens, &changed);
    UpdateDigit(Ones, &changed);
    if (!changed)
        Scheduler_SuspendSlot(ScrollTimer);
    else
        Invalidate(0, false);
}

void CNumCounter::SetValue(int number, bool animate) {
    increasing = abs(number) > abs(value);
    value = number;
    if (number > Maximum || number < -Maximum)
        number %= Modulus;
    if (number < 0)
        number = -number;

    const int height = images[DigitFrame]->dimensions.y;
    targetOffsets[Hundreds] = number / 100;
    number -= targetOffsets[Hundreds] * 100;
    targetOffsets[Tens] = number / 10;
    number -= targetOffsets[Tens] * 10;
    targetOffsets[Ones] = number;
    targetOffsets[Hundreds] *= height;
    targetOffsets[Tens] *= height;
    targetOffsets[Ones] *= height;

    if (!animate) {
        offsets[Hundreds] = targetOffsets[Hundreds];
        offsets[Tens] = targetOffsets[Tens];
        offsets[Ones] = targetOffsets[Ones];
    } else if (targetOffsets[Hundreds] != offsets[Hundreds] ||
               targetOffsets[Tens] != offsets[Tens] ||
               targetOffsets[Ones] != offsets[Ones]) {
        Scheduler_ResumeSlot(ScrollTimer, EventSlot::Now);
    }
}

CNumCounter::CNumCounter() {}

ClassRegEntry* CNumCounter::GetObjectClassTable() {
    return &numCounterClass;
}

void CNumCounter::Render() {
    const IDSImage::Point& size = images[DigitFrame]->dimensions;
    CDSRect dest(screenBounds.left, screenBounds.top, 0, 0);
    dest.SetSize(size);
    IDSImage* buffer = dsApp->GetBackBuffer();
    for (int i = 0; i < DigitCount; ++i) {
        int offset = offsets[i];
        CDSRect source(dest.left, dest.top, dest.right, dest.bottom);
        source.MoveTo(0, offset);
        buffer->BlitDispatch(&dest, images[DigitStrip], &source, NULL);

        int overflow = source.bottom - images[DigitStrip]->dimensions.y;
        if (overflow > 0) {
            CDSRect tail(dest.left, dest.top, dest.right, dest.bottom);
            tail.top += size.y - overflow;
            CDSRect head(0, 0, tail.right - tail.left, tail.bottom - tail.top);
            buffer->BlitDispatch(&tail, images[DigitStrip], &head, NULL);
        }

        if (value < 0)
            buffer->FillRect(&dest, NegativeColor, NegativeOpacity);
        buffer->BlitDispatch(&dest, images[DigitFrame], NULL, NULL);
        dest.Offset(size.x + DigitGap, 0);
    }
}

void* CNumCounter::CreateObject() {
    return new CNumCounter;
}

static uint counterImages[] = {CNumCounter::DigitStripResource, CNumCounter::DigitFrameResource};

CNumCounter::CNumCounter(int x, int y, int initialValue) {
    IDSStorage* resources = dsApp->resources;
    for (int i = 0; i < ImageCount; ++i)
        images[i].AssignResource(resources->GetResource(counterImages[i], NULL));

    value = 0;
    offsets[Hundreds] = offsets[Tens] = offsets[Ones] = 0;
    targetOffsets[Hundreds] = targetOffsets[Tens] = targetOffsets[Ones] = 0;

    bounds.SetOrigin(x, y);
    bounds.SetCorner(bounds.left + images[DigitStrip]->dimensions.x * DigitCount + DigitGap * (DigitCount - 1),
                     bounds.top + images[DigitFrame]->dimensions.y);
    Scheduler_RegisterEventSlot(ScrollTimer, ScrollIntervalMs,
                                EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
    increasing = true;
    SetValue(initialValue, false);
}
