#include "_Globals.h"

#include "CDSStreamException.h"
#include "CBulanci.h"
#include <stddef.h>
#include <stdlib.h>

// !FUNC 0x0040ace0 BEGIN
int _Globals::RandomRange(int lower, int upper) {
    return lower + rand() * (upper - lower + 1) / (RAND_MAX + 1);
}
// !FUNC 0x0040ace0 END

// !FUNC 0x00422500 BEGIN
/* 422500-422541 00041 */
int _Globals::ComputeSpatialPan(const RECT* bounds) {
    int center = (bounds->left + bounds->right) / 2;
    if (center > 800)
        center = 800;
    else if (center < 0)
        center = 0;
    return center * 3000 / 800 - 1500;
}
// !FUNC 0x00422500 END

// !FUNC 0x00430270 BEGIN
/* 430270-4302DE 0006E */
void _Globals::RaiseStreamException(uint error, IDSStream* stream) {
    throw new CDSStreamException(error, stream);
}
// !FUNC 0x00430270 END

