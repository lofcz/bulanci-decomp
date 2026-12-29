#pragma once

namespace GameText {
    enum Id {
#define GAME_TEXT(name, text) name,
#include "GameText.inc"
#undef GAME_TEXT
        Count
    };
}
