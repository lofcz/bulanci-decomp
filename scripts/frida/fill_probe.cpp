// The engine creates this table when DirectDraw starts. Share its read-only
// contents with the full VC8 translation unit loaded into the disposable game.
#include "CDSBlit.h"

extern "C" {
    void* alphaBlendTable = 0;
    __declspec(dllexport) void __cdecl UseBlendTable(void* table) {
        alphaBlendTable = table;
    }
}
