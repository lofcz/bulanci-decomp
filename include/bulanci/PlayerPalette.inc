struct PlayerPalette {
    enum { ChannelBits = 6, Levels = 1 << ChannelBits, RampSize = 16 };
    uint ega[RampSize];
    uint grays[RampSize];
    uint reds[RampSize];
    uint pinks[8];
    uint oranges[8];
    uint yellows[RampSize];
    uint limes[8];
    uint lightGreens[8];
    uint greens[RampSize];
    uint blues[48];
    uint peaches[RampSize];
    uint browns[32];
    uint black[47];
    uint white;
};

C_ASSERT(sizeof(PlayerPalette) == CDSRasterBlit::MaxPaletteEntries * sizeof(uint));

#define VGA_CHANNEL(x) ((x) ? (((x) << 2) | 3) : 0)
#define VGA_RGB(r, g, b) ((VGA_CHANNEL(r) << 16) | (VGA_CHANNEL(g) << 8) | VGA_CHANNEL(b))
#define VGA_BLUE(rg, b) VGA_RGB(rg, rg, b)
#define EGA_CHANNEL(i, bit) ((((i) & (bit)) ? 42 : 0) + (((i) & 8) ? 21 : 0))
#define EGA_COLOR(i) VGA_RGB(EGA_CHANNEL(i, 4), (i) == 6 ? 21 : EGA_CHANNEL(i, 2), EGA_CHANNEL(i, 1))
#define VGA_RAMP(first, last, i) \
    (((first) * PlayerPalette::Levels - (i) * (((first) - (last)) * PlayerPalette::Levels / \
                                              (PlayerPalette::RampSize - 1))) / PlayerPalette::Levels)
#define VGA_GRAY(i) VGA_RGB(VGA_RAMP(59, 8, i), VGA_RAMP(59, 8, i), VGA_RAMP(59, 8, i))
#define VGA_RED(i) VGA_RGB(VGA_RAMP(63, 16, i), 0, 0)
#define VGA_GREEN(i) VGA_RGB((i) >= 4, VGA_RAMP(63, 16, i), 0)
#define VGA_ROW(color) { color(0), color(1), color(2), color(3), color(4), color(5), color(6), color(7), \
                         color(8), color(9), color(10), color(11), color(12), color(13), color(14), color(15) }

static PlayerPalette basePlayerPalette = {
    VGA_ROW(EGA_COLOR),
    VGA_ROW(VGA_GRAY),
    VGA_ROW(VGA_RED),
    {
        VGA_RGB(63, 54, 54), VGA_RGB(63, 46, 46), VGA_RGB(63, 39, 39), VGA_RGB(63, 31, 31),
        VGA_RGB(63, 23, 23), VGA_RGB(63, 16, 16), VGA_RGB(63, 8, 8), VGA_RGB(63, 0, 0)
    },
    {
        VGA_RGB(63, 42, 23), VGA_RGB(63, 38, 16), VGA_RGB(63, 34, 8), VGA_RGB(63, 30, 0),
        VGA_RGB(57, 27, 0), VGA_RGB(51, 24, 0), VGA_RGB(45, 21, 0), VGA_RGB(39, 19, 0)
    },
    {
        VGA_RGB(63, 63, 54), VGA_RGB(62, 62, 44), VGA_RGB(62, 61, 33), VGA_RGB(61, 60, 24),
        VGA_RGB(61, 59, 14), VGA_RGB(59, 57, 12), VGA_RGB(58, 55, 10), VGA_RGB(56, 53, 9),
        VGA_RGB(54, 50, 7), VGA_RGB(52, 48, 6), VGA_RGB(50, 45, 4), VGA_RGB(48, 43, 3),
        VGA_RGB(46, 41, 2), VGA_RGB(44, 38, 1), VGA_RGB(42, 36, 0), VGA_RGB(40, 34, 0)
    },
    {
        VGA_RGB(52, 63, 23), VGA_RGB(49, 63, 16), VGA_RGB(45, 63, 8), VGA_RGB(40, 63, 0),
        VGA_RGB(36, 57, 0), VGA_RGB(32, 51, 0), VGA_RGB(29, 45, 0), VGA_RGB(24, 39, 0)
    },
    {
        VGA_RGB(54, 63, 54), VGA_RGB(47, 63, 46), VGA_RGB(39, 63, 39), VGA_RGB(32, 63, 31),
        VGA_RGB(24, 63, 23), VGA_RGB(16, 63, 16), VGA_RGB(8, 63, 8), VGA_RGB(0, 63, 0)
    },
    VGA_ROW(VGA_GREEN),
    {
        VGA_BLUE(60, 62), VGA_BLUE(57, 61), VGA_BLUE(55, 60), VGA_BLUE(53, 59), VGA_BLUE(51, 58), VGA_BLUE(49, 57),
        VGA_BLUE(47, 56), VGA_BLUE(45, 55), VGA_BLUE(43, 54), VGA_BLUE(41, 53), VGA_BLUE(39, 52), VGA_BLUE(37, 51),
        VGA_BLUE(36, 50), VGA_BLUE(34, 49), VGA_BLUE(32, 48), VGA_BLUE(30, 47), VGA_BLUE(29, 46), VGA_BLUE(27, 45),
        VGA_BLUE(26, 44), VGA_BLUE(24, 43), VGA_BLUE(23, 42), VGA_BLUE(21, 41), VGA_BLUE(20, 40), VGA_BLUE(19, 39),
        VGA_BLUE(17, 38), VGA_BLUE(16, 37), VGA_BLUE(15, 36), VGA_BLUE(14, 35), VGA_BLUE(12, 34), VGA_BLUE(11, 33),
        VGA_BLUE(10, 32), VGA_BLUE(9, 31), VGA_BLUE(8, 30), VGA_BLUE(8, 29), VGA_BLUE(7, 28), VGA_BLUE(6, 27),
        VGA_BLUE(5, 26), VGA_BLUE(4, 25), VGA_BLUE(3, 24), VGA_BLUE(3, 23), VGA_BLUE(2, 22), VGA_BLUE(1, 21),
        VGA_BLUE(1, 21), VGA_BLUE(1, 20), VGA_BLUE(0, 19), VGA_BLUE(0, 18), VGA_BLUE(0, 17), VGA_BLUE(0, 16)
    },
    {
        VGA_RGB(63, 54, 48), VGA_RGB(63, 52, 44), VGA_RGB(63, 50, 41), VGA_RGB(63, 48, 38),
        VGA_RGB(63, 46, 35), VGA_RGB(63, 44, 31), VGA_RGB(63, 42, 28), VGA_RGB(63, 40, 25),
        VGA_RGB(63, 38, 21), VGA_RGB(63, 36, 18), VGA_RGB(63, 34, 15), VGA_RGB(63, 32, 12),
        VGA_RGB(63, 30, 8), VGA_RGB(63, 28, 5), VGA_RGB(63, 26, 2), VGA_RGB(63, 24, 0)
    },
    {
        VGA_RGB(63, 58, 57), VGA_RGB(61, 55, 53), VGA_RGB(59, 52, 50), VGA_RGB(57, 49, 47),
        VGA_RGB(56, 46, 43), VGA_RGB(54, 44, 40), VGA_RGB(52, 41, 37), VGA_RGB(50, 39, 34),
        VGA_RGB(49, 37, 32), VGA_RGB(47, 35, 29), VGA_RGB(45, 33, 27), VGA_RGB(44, 31, 24),
        VGA_RGB(42, 29, 22), VGA_RGB(40, 27, 20), VGA_RGB(38, 25, 18), VGA_RGB(37, 24, 16),
        VGA_RGB(35, 23, 15), VGA_RGB(33, 22, 14), VGA_RGB(32, 21, 13), VGA_RGB(30, 20, 12),
        VGA_RGB(28, 19, 11), VGA_RGB(26, 18, 10), VGA_RGB(25, 18, 9), VGA_RGB(23, 17, 9),
        VGA_RGB(21, 16, 8), VGA_RGB(20, 14, 7), VGA_RGB(18, 14, 6), VGA_RGB(16, 12, 5),
        VGA_RGB(15, 11, 5), VGA_RGB(13, 10, 4), VGA_RGB(11, 9, 3), VGA_RGB(10, 8, 3)
    },
    { 0 },
    VGA_RGB(63, 63, 63)
};

#undef VGA_ROW
#undef VGA_GREEN
#undef VGA_RED
#undef VGA_GRAY
#undef VGA_RAMP
#undef EGA_COLOR
#undef EGA_CHANNEL
#undef VGA_BLUE
#undef VGA_RGB
#undef VGA_CHANNEL
