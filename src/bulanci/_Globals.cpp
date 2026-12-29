#include "_Globals.h"
#include "CDSStreamException.h"
#include "CBulanci.h"
#include <stddef.h>
#include <stdlib.h>

int _Globals::RandomRange(int lower, int upper) {
    return lower + rand() * (upper - lower + 1) / (RAND_MAX + 1);
}

int _Globals::ComputeSpatialPan(const RECT* bounds) {
    int center = (bounds->left + bounds->right) / 2;
    if (center > 800)
        center = 800;
    else if (center < 0)
        center = 0;
    return center * 3000 / 800 - 1500;
}

void _Globals::RaiseStreamException(uint error, IDSStream* stream) {
    throw new CDSStreamException(error, stream);
}
