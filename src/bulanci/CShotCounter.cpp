#include "CShotCounter.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

enum {
    AmmoBackgroundImage = 0x100a6, ReloadBarImage = 0x1007c,
    PistolRoundImage = 0x1006c, DetonatorImage = 0x100a5
};
static uint shotImages[] = { AmmoBackgroundImage, ReloadBarImage, PistolRoundImage };

// !FUNC 0x0047c230 BEGIN
ClassRegEntry shotCounterClass(CShotCounter::ClassId, &DAT_004b3bac, CShotCounter::CreateObject);
// !FUNC 0x0047c230 END

// !FUNC 0x0047e470 BEGIN
// !FUNC 0x0047e470 END

// !FUNC 0x00426e10 BEGIN
void CShotCounter::Render() {
    CDSImage::Raster* target = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    target->BlitDispatch(&screenBounds, images[Background], NULL, NULL);
    if (!limit)
        return;

    if (reloading) {
        CDSImage::Raster* bar = images[ReloadBar];
        int width = amount * bar->dimensions.x / (limit - 1);
        CDSRect source(0, 0, 0, 0);
        CDSRect dest(0, 0, 0, 0);
        source.SetSize(IDSImage::Point(width, bar->dimensions.y));
        dest = source;
        dest.Offset(screenBounds.left + 1, screenBounds.top + 1);
        target->BlitDispatch(&dest, bar, &source, NULL);
    } else if (images[AmmoIcon]) {
        CDSImage::Raster* shot = images[AmmoIcon];
        CDSRect dest(0, 0, 0, 0);
        float gap = float(images[Background]->dimensions.x - shot->dimensions.x * limit) / limit;
        dest.SetOrigin(screenBounds.TopLeft());
        dest.SetSize(shot->dimensions);
        dest.Offset(int(gap * 0.5 + 0.5), 2);
        int start = dest.left;
        for (uchar i = 0; i < amount; ++i) {
            int x = start + int(i * gap + 0.5) + i * shot->dimensions.x;
            dest.MoveTo(x, dest.top);
            target->BlitDispatch(&dest, images[AmmoIcon], NULL, NULL);
        }
    } else if (images[Detonator]) {
        target->BlitDispatch(&screenBounds, images[Detonator], NULL, NULL);
    }
}
// !FUNC 0x00426e10 END

// !FUNC 0x00427210 BEGIN
CShotCounter::CShotCounter() {}
// !FUNC 0x00427210 END

// !FUNC 0x00427290 BEGIN
ClassRegEntry* CShotCounter::GetObjectClassTable() {
    return &shotCounterClass;
}
// !FUNC 0x00427290 END

// !FUNC 0x004272a0 BEGIN
// !FUNC 0x004272a0 END

// !FUNC 0x004272b0 BEGIN
// !FUNC 0x004272b0 END

// !FUNC 0x004272d0 BEGIN
// !FUNC 0x004272d0 END

// !FUNC 0x00427a60 BEGIN
// !FUNC 0x00427a60 END

// !FUNC 0x004272c0 BEGIN
// !FUNC 0x004272c0 END

// !FUNC 0x00426d70 BEGIN
void CShotCounter::SetEmptyAmmo(uchar count, uchar capacity) {
    amount = count;
    limit = capacity;
    reloading = true;
    Invalidate(NULL, false);
}
// !FUNC 0x00426d70 END

// !FUNC 0x004279f0 BEGIN
void* CShotCounter::CreateObject() {
    return new CShotCounter;
}
// !FUNC 0x004279f0 END

// !FUNC 0x00427c30 BEGIN
void CShotCounter::SetAmmo(CDSImage::Raster* icon, uchar count, uchar capacity) {
    images[AmmoIcon] = NULL;
    if (icon) {
        icon->AddRef();
        images[AmmoIcon] = icon;
    }
    amount = count;
    limit = capacity;
    reloading = false;
    Invalidate(NULL, false);
}
// !FUNC 0x00427c30 END

// !FUNC 0x00427e30 BEGIN
CShotCounter::CShotCounter(int x, int y) {
    IDSStorage* catalog = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    for (int i = 0; i < Detonator; ++i)
        images[i].AssignResource(catalog->GetResource(shotImages[i], NULL));
    amount = 0;
    limit = 0;
    bounds.SetOrigin(x, y);
    const CDSImage::Point& size = images[Background]->dimensions;
    const CDSRect::Corner& pos = bounds.TopLeft();
    bounds.SetCorner(pos.x + size.x, pos.y + size.y);
    images[Detonator].AssignResource(catalog->GetResource(DetonatorImage, NULL));
}
// !FUNC 0x00427e30 END
