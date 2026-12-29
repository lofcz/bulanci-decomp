#include "CDSStaticTexts.h"
#include <stdlib.h>

const wchar_t* gameEmptyString = L"";
const wchar_t* gameLineBreak = L"\r\n";

static const wchar_t* textTable[] = {
#define GAME_TEXT(name, text) text,
#include "GameText.inc"
#undef GAME_TEXT
};

C_ASSERT(_countof(textTable) == GameText::Count);

CDSStaticTexts gameTexts(textTable, GameText::Count);
