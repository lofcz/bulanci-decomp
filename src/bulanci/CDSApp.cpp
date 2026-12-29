#include "CDSApp.h"

// !PROLOGUE BEGIN
#include "CDSPtrSlotVec.h"
#include "_Globals.h"
extern "C" __declspec(dllimport) DWORD __stdcall timeGetTime();
STATIC_ASSERT(sizeof(CDSView) == 0x68);
STATIC_ASSERT(sizeof(CDSBackBuffer) == 0x50);
STATIC_ASSERT(sizeof(tWAVEFORMATEX) == 18);
// !PROLOGUE END

// !FUNC 0x004033a0 BEGIN
/* 4033A0-4033A5 00005 */
uint CDSApp::CDSView_GetDataKindStubZero(int) {
    return 0;
}
// !FUNC 0x004033a0 END

// !FUNC 0x00429db0 BEGIN
/* 429DB0-429F6D 001BD */
uchar CDSApp::CDSApp_DispatchInputEvent(CDSEventRecord* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429db0 END


// !FUNC 0x0042afd0 BEGIN
/* 42AFD0-42B123 00153 */
void* CDSApp::CDSApp_InitCreateObjectShell() { STUB_BODY(); return 0; }
// !FUNC 0x0042afd0 END

// !FUNC 0x0042b130 BEGIN
/* 42B130-42B136 00006 */
uchar* CDSApp::CDSApp_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b3b20);
}
// !FUNC 0x0042b130 END

// !FUNC 0x0042b140 BEGIN
/* 42B140-42B148 00008 */
uchar CDSApp::CDSApp_Referenced_GetTypeInfo(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b140 END

// !FUNC 0x0042b150 BEGIN
/* 42B150-42B158 00008 */
uchar CDSApp::CDSApp_EventHandler_GetTypeInfo(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b150 END

// !FUNC 0x0042b160 BEGIN
/* 42B160-42B168 00008 */
uchar CDSApp::CDSApp_Chain_GetTypeInfo(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b160 END

// !FUNC 0x0042b3d0 BEGIN
/* 42B3D0-42B477 000A7 */
uchar CDSApp::CDSApp_ShutdownFromScalarDtor(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b3d0 END

// !FUNC 0x0042b477 BEGIN
/* 42B477-42B487 00010 */
uchar* CDSApp::Catch_0042b477() { STUB_BODY(); return 0; }
// !FUNC 0x0042b477 END

// !FUNC 0x0042b48c BEGIN
/* 42B48C-42B55F 000D3 */
void CDSApp::CDSApp_ReleaseMembers() { STUB_BODY(); }
// !FUNC 0x0042b48c END

// !FUNC 0x0042b560 BEGIN
/* 42B560-42B592 00032 */
void CDSApp::CDSApp_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0042b560 END

// !FUNC 0x0042b8e0 BEGIN
/* 42B8E0-42B8E8 00008 */
uchar CDSApp::CDSApp_ChainDtorBody(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b8e0 END

// !FUNC 0x0042b8f0 BEGIN
/* 42B8F0-42B8F8 00008 */
uchar CDSApp::CDSApp_ReferencedDtorBody(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b8f0 END

// !FUNC 0x0042b900 BEGIN
/* 42B900-42B908 00008 */
uchar CDSApp::CDSApp_EventHandlerDtorBody(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b900 END

// !FUNC 0x0042b980 BEGIN
/* 42B980-42B99E 0001E */
void* CDSApp::CDSApp_DtorScalar(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b980 END



// !FUNC 0x0042e770 BEGIN
/* 42E770-42E786 00016 */
void CDSApp::CDSApp_InitClock() {
    DAT_004b3bdc = timeGetTime();
    DAT_004b3bd8 = 0;
}
// !FUNC 0x0042e770 END

// !FUNC 0x0042e790 BEGIN
/* 42E790-42E7A2 00012 */
void CDSApp::CDSApp_UpdateClock() {
    DAT_004b3bd8 = timeGetTime() - DAT_004b3bdc;
}
// !FUNC 0x0042e790 END

// !FUNC 0x0042f530 BEGIN
/* 42F530-42F590 00060 */
void CDSApp::ReleaseResourceIndexSlots() {
    if (DAT_004b7bf8) {
        for (uint i = DAT_004b7c10.count; i != 0; ) {
            --i;
            if (DAT_004b7c10.entries[i]) {
                CDSObject* resource = static_cast<CDSObject*>(DAT_004b7c10.entries[i]);
                resource->objectVtable->release(resource);
                DAT_004b7c10.entries[i] = 0;
            }
        }
        DAT_004b7c10.CDSPtrSlotVec_Resize(0);
        DAT_004b7bf8 = 0;
    }
}
// !FUNC 0x0042f530 END

// !FUNC 0x00437fb0 BEGIN
/* 437FB0-437FDF 0002F */
uchar CDSApp::RegWriteDword(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00437fb0 END

// !FUNC 0x0043c9f0 BEGIN
/* 43C9F0-43CA3A 0004A */
void CDSApp::CDSApp_FillPCMWaveFormat(tWAVEFORMATEX* format, ushort channels, uint rate, ushort bits) {
    format->wFormatTag = 1; // WAVE_FORMAT_PCM
    format->nChannels = channels;
    format->nSamplesPerSec = rate;
    format->wBitsPerSample = bits;
    format->nBlockAlign = static_cast<WORD>(channels * bits / 8);
    format->nAvgBytesPerSec = rate * format->nBlockAlign;
    format->cbSize = 0;
}
// !FUNC 0x0043c9f0 END

// !FUNC 0x0043cb20 BEGIN
/* 43CB20-43CBB2 00092 */
int CDSApp::CDSApp_CreateSoundBuffer(ushort param_1, int param_2, ushort param_3, uint param_4, uint param_5) { STUB_BODY(); return 0; }
// !FUNC 0x0043cb20 END


// !FUNC 0x004465b0 BEGIN
/* 4465B0-4465CF 0001F */
void CDSApp::CDSApp_FreeAlphaBlendLut() {
    if (DAT_004b84f8) {
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(DAT_004b84f8);
        DAT_004b84f8 = 0;
    }
}
// !FUNC 0x004465b0 END

// !FUNC 0x00467430 BEGIN
/* 467430-467431 00001 */
// Shared by several empty virtual hooks, including stream flush.
void CDSApp::CDSApp_PreCreateHook() {}
// !FUNC 0x00467430 END

// !FUNC 0x00429bd0 BEGIN
/* 429BD0-429BF6 00026 */
uchar CDSApp::CDSApp_RestoreLostSurfaces() {
    return primarySurface->vtable->Restore(primarySurface) >= 0 && backBuffer.RestoreSurface();
}
// !FUNC 0x00429bd0 END

// !FUNC 0x0042b170 BEGIN
/* 42B170-42B39B 0022B */
void CDSApp::CDSApp_ctor(short* param_1, short* param_2) { STUB_BODY(); }
// !FUNC 0x0042b170 END

// !FUNC 0x0042b5a0 BEGIN
/* 42B5A0-42B895 002F5 */
void CDSApp::CDSApp_AddDirtyRectCoalesced(DirtyRectList* list, const RECT* area) { STUB_BODY(); }
// !FUNC 0x0042b5a0 END

// !FUNC 0x0042b8a0 BEGIN
/* 42B8A0-42B8B4 00014 */
void CDSApp::CDSApp_AddDirtyRect(const RECT* area) { STUB_BODY(); }
// !FUNC 0x0042b8a0 END

