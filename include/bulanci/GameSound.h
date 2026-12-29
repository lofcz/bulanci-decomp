#pragma once

#include <globals.h>

namespace GameSound {
    int GetPan(const RECT* bounds);
    void PlayWeaponSound(int sound, uchar kind, const RECT* bounds);
}
