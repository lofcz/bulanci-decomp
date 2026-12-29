// The engine creates this table when DirectDraw starts. Share its read-only
// contents with the full VC8 translation unit loaded into the disposable game.
#include "CDSBlit.h"
#include "CDSRasterBlit.h"

short* CDSRasterBlit::alphaBlendTable;

extern "C" __declspec(dllexport) void __cdecl UseBlendTable(short* table) {
    CDSRasterBlit::alphaBlendTable = table;
}
