#pragma once

#include <globals.h>

namespace CDSSortedSearch {

inline int Result(int lowerBound, BOOL found) {
    return found ? lowerBound : -1 - lowerBound;
}

inline int InsertionIndex(int result) {
    return result < 0 ? -1 - result : result;
}

}
