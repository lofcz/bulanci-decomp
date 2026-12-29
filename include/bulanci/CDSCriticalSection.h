#ifndef BULANCI_CDS_CRITICAL_SECTION_H
#define BULANCI_CDS_CRITICAL_SECTION_H

#include <globals.h>

extern "C" {
    __declspec(dllimport) void __stdcall InitializeCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall DeleteCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall EnterCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall LeaveCriticalSection(CRITICAL_SECTION* section);
}

class CDSCriticalSection : public CRITICAL_SECTION {
    CDSCriticalSection(const CDSCriticalSection&);
    CDSCriticalSection& operator=(const CDSCriticalSection&);

public:
    CDSCriticalSection() { InitializeCriticalSection(this); }
    void Enter() { EnterCriticalSection(this); }
    void Leave() { LeaveCriticalSection(this); }

    // !FUNC 0x004011d0 BEGIN
    ~CDSCriticalSection() { DeleteCriticalSection(this); }
    // !FUNC 0x004011d0 END
};

class CDSLockGuard {
    CDSCriticalSection* section;

    CDSLockGuard(const CDSLockGuard&);
    CDSLockGuard& operator=(const CDSLockGuard&);

public:
    explicit CDSLockGuard(CDSCriticalSection* lock) : section(lock) { section->Enter(); }

    // !FUNC 0x004339e0 BEGIN
    ~CDSLockGuard() { section->Leave(); }
    // !FUNC 0x004339e0 END
};

STATIC_ASSERT(sizeof(CDSCriticalSection) == 0x18);
STATIC_ASSERT(sizeof(CDSLockGuard) == 4);

#endif
