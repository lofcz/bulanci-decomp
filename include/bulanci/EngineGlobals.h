#pragma once

class CDSAllocator;
struct CDSClassRegistry;

extern "C" {

extern CDSAllocator dsAllocator;
extern CDSApp* dsApp;
extern int imageColorCounts[];
extern uint (__stdcall *getThreadCodePage)();
extern uint imageBitsPerPixel[];

}
