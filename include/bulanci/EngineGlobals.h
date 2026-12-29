#pragma once

class CDSAllocator;
class CDSQueue;
class CDSRect;
struct CDSClassRegistry;

extern "C" {

extern const char* bonusKeySequences[3];
extern const struct _GUID bulanciApplicationGuid;
extern const wchar_t* appLineBreak;
extern const wchar_t* emptyAppText;
extern const wchar_t* windowedValueName;

extern CDSAllocator dsAllocator;
extern CDSApp* dsApp;
extern CDSCollection* updatedItems;
extern CDSPtrSlotVec registeredResources;
extern CDSQueue* eventQueue;
extern CDSRect renderClip;
extern CDSView* modalView;
extern CDSView* mouseOverView;
extern HINSTANCE appInstance;
extern HWND mainWindow;
extern int imageColorCounts[];
extern uint (__stdcall *getThreadCodePage)();
extern uint basePlayerPalette[];
extern uint elapsedMilliseconds;
extern uint imageBitsPerPixel[];
extern uint playerTints[];
extern uint registeredResourceCount;
extern uint startMilliseconds;
extern uint updateClientCount;
extern void* alphaBlendTable;

}
