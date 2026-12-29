#include "CDSRasterBlit.h"

namespace CDSRasterBlit {
    // The original pixel kernels remain external until their code is matched.
    template<Format Source, Format Destination>
    struct Blit {
        static Opaque Copy;
        static Keyed CopyKeyed;
        static Opacity Blend;
        static Mask BlendMask;
        static MaskOpacity BlendMaskOpacity;
    };

    Opaque* opaque[TableSize] = {
        0, 0, 0, Blit<Indexed1, Indexed8>::Copy, Blit<Indexed1, RGB565>::Copy,
        Blit<Indexed1, BGR24>::Copy, Blit<Indexed1, BGRA32>::Copy, 0,
        0, 0, 0, Blit<Indexed2, Indexed8>::Copy, Blit<Indexed2, RGB565>::Copy,
        Blit<Indexed2, BGR24>::Copy, Blit<Indexed2, BGRA32>::Copy, 0,
        0, 0, 0, Blit<Indexed4, Indexed8>::Copy, Blit<Indexed4, RGB565>::Copy,
        Blit<Indexed4, BGR24>::Copy, Blit<Indexed4, BGRA32>::Copy, 0,
        0, 0, 0, Blit<Indexed8, Indexed8>::Copy, Blit<Indexed8, RGB565>::Copy,
        Blit<Indexed8, BGR24>::Copy, Blit<Indexed8, BGRA32>::Copy, 0,
        0, 0, 0, Blit<RGB565, Indexed8>::Copy, Blit<RGB565, RGB565>::Copy,
        Blit<RGB565, BGR24>::Copy, Blit<RGB565, BGRA32>::Copy, 0,
        0, 0, 0, Blit<BGR24, Indexed8>::Copy, Blit<BGR24, RGB565>::Copy,
        Blit<BGR24, BGR24>::Copy, Blit<BGR24, BGRA32>::Copy, 0,
        0, 0, 0, Blit<BGRA32, Indexed8>::Copy, Blit<BGRA32, RGB565>::Copy,
        Blit<BGRA32, BGR24>::Copy, Blit<BGRA32, BGRA32>::Copy, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };

    Keyed* keyed[TableSize] = {
        0, 0, 0, 0, Blit<Indexed1, RGB565>::CopyKeyed,
        Blit<Indexed1, BGR24>::CopyKeyed, Blit<Indexed1, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<Indexed2, RGB565>::CopyKeyed,
        Blit<Indexed2, BGR24>::CopyKeyed, Blit<Indexed2, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<Indexed4, RGB565>::CopyKeyed,
        Blit<Indexed4, BGR24>::CopyKeyed, Blit<Indexed4, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<Indexed8, RGB565>::CopyKeyed,
        Blit<Indexed8, BGR24>::CopyKeyed, Blit<Indexed8, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<RGB565, RGB565>::CopyKeyed,
        Blit<RGB565, BGR24>::CopyKeyed, Blit<RGB565, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<BGR24, RGB565>::CopyKeyed,
        Blit<BGR24, BGR24>::CopyKeyed, Blit<BGR24, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<BGRA32, RGB565>::CopyKeyed,
        Blit<BGRA32, BGR24>::CopyKeyed, Blit<BGRA32, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };

    Opacity* opacity[TableSize] = {
        0, 0, 0, 0, Blit<Indexed1, RGB565>::Blend,
        Blit<Indexed1, BGR24>::Blend, Blit<Indexed1, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<Indexed2, RGB565>::Blend,
        Blit<Indexed2, BGR24>::Blend, Blit<Indexed2, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<Indexed4, RGB565>::Blend,
        Blit<Indexed4, BGR24>::Blend, Blit<Indexed4, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<Indexed8, RGB565>::Blend,
        Blit<Indexed8, BGR24>::Blend, Blit<Indexed8, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<RGB565, RGB565>::Blend,
        Blit<RGB565, BGR24>::Blend, Blit<RGB565, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<BGR24, RGB565>::Blend,
        Blit<BGR24, BGR24>::Blend, Blit<BGR24, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<BGRA32, RGB565>::Blend,
        Blit<BGRA32, BGR24>::Blend, Blit<BGRA32, BGRA32>::Blend, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };

    Mask* mask[TableSize] = {
        0, 0, 0, 0, Blit<Indexed1, RGB565>::BlendMask,
        Blit<Indexed1, BGR24>::BlendMask, Blit<Indexed1, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<Indexed2, RGB565>::BlendMask,
        Blit<Indexed2, BGR24>::BlendMask, Blit<Indexed2, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<Indexed4, RGB565>::BlendMask,
        Blit<Indexed4, BGR24>::BlendMask, Blit<Indexed4, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<Indexed8, RGB565>::BlendMask,
        Blit<Indexed8, BGR24>::BlendMask, Blit<Indexed8, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<RGB565, RGB565>::BlendMask,
        Blit<RGB565, BGR24>::BlendMask, Blit<RGB565, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<BGR24, RGB565>::BlendMask,
        Blit<BGR24, BGR24>::BlendMask, Blit<BGR24, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<BGRA32, RGB565>::BlendMask,
        Blit<BGRA32, BGR24>::BlendMask, Blit<BGRA32, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };

    MaskOpacity* maskOpacity[TableSize] = {
        0, 0, 0, 0, Blit<Indexed1, RGB565>::BlendMaskOpacity,
        Blit<Indexed1, BGR24>::BlendMaskOpacity, Blit<Indexed1, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<Indexed2, RGB565>::BlendMaskOpacity,
        Blit<Indexed2, BGR24>::BlendMaskOpacity, Blit<Indexed2, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<Indexed4, RGB565>::BlendMaskOpacity,
        Blit<Indexed4, BGR24>::BlendMaskOpacity, Blit<Indexed4, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<Indexed8, RGB565>::BlendMaskOpacity,
        Blit<Indexed8, BGR24>::BlendMaskOpacity, Blit<Indexed8, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<RGB565, RGB565>::BlendMaskOpacity,
        Blit<RGB565, BGR24>::BlendMaskOpacity, Blit<RGB565, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<BGR24, RGB565>::BlendMaskOpacity,
        Blit<BGR24, BGR24>::BlendMaskOpacity, Blit<BGR24, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<BGRA32, RGB565>::BlendMaskOpacity,
        Blit<BGRA32, BGR24>::BlendMaskOpacity, Blit<BGRA32, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };
}
