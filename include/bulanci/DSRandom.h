#pragma once

#include <stdlib.h>

namespace DSRandom {
    inline int Below(int limit) {
        return rand() * limit / (RAND_MAX + 1);
    }

    inline int Between(int first, int last) {
        return first + Below(last - first + 1);
    }
}
