#pragma once

class CDSAllocator;
struct CDSClassRegistry;

extern "C" {

extern const char* bonusKeySequences[3];
extern const struct _GUID bulanciApplicationGuid;

extern CDSAllocator dsAllocator;
extern CDSApp* dsApp;
extern int imageColorCounts[];
extern uint (__stdcall *getThreadCodePage)();
extern uint basePlayerPalette[];
extern uint imageBitsPerPixel[];
extern uint playerTints[];

}
