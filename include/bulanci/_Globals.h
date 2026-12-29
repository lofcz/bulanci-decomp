#pragma once

#include <globals.h>
#include "CDsString.h"

class _Globals {
public:
    static int WidgetStateFlags_ToTintColor(ushort flags);
    static int RandomRange(int lower, int upper);
    static void TriggerSoundEffect(int sound, uchar kind, const RECT* bounds);
    static int ComputeSpatialPan(const RECT* bounds);
    static void RaiseStreamException(uint operation, IDSStream* stream);
    static void ThrowStreamErrorNoReturn(uint operation, IDSStream* stream, uint systemError = ERROR_SUCCESS);
};
