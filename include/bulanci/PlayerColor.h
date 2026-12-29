#pragma once

#define PLAYER_COLORS(ENTRY) \
    ENTRY(Green,  0x088d00) \
    ENTRY(Pink,   0xcf5757) \
    ENTRY(Brown,  0x9c7157) \
    ENTRY(Red,    0xd73308) \
    ENTRY(Yellow, 0xb3a900) \
    ENTRY(Purple, 0xbb64bb) \
    ENTRY(Blue,   0x7b7bc0) \
    ENTRY(Black,  0x5f5f5f)

namespace PlayerColor {
#define COLOR_INDEX(name, rgb) name,
    enum Index { Random = -1, PLAYER_COLORS(COLOR_INDEX) Count };
#undef COLOR_INDEX

#define COLOR_TINT(name, rgb) name##Tint = rgb,
    enum Tint { PLAYER_COLORS(COLOR_TINT) GrayTint = 0x888888 };
#undef COLOR_TINT
}
