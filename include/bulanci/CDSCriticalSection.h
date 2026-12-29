#pragma once

#include <globals.h>

class CDSCriticalSection : public CRITICAL_SECTION {
    CDSCriticalSection(const CDSCriticalSection&);
    CDSCriticalSection& operator=(const CDSCriticalSection&);
public:
    CDSCriticalSection() { InitializeCriticalSection(this); }
    void Enter() { EnterCriticalSection(this); }
    void Leave() { LeaveCriticalSection(this); }

    ~CDSCriticalSection() { DeleteCriticalSection(this); }
};

class CDSLockGuard {
    CDSCriticalSection* section;

    CDSLockGuard(const CDSLockGuard&);
    CDSLockGuard& operator=(const CDSLockGuard&);
public:
    explicit CDSLockGuard(CDSCriticalSection* lock) : section(lock) { section->Enter(); }

    ~CDSLockGuard() { section->Leave(); }
};

STATIC_ASSERT(sizeof(CDSCriticalSection) == 0x18);
STATIC_ASSERT(sizeof(CDSLockGuard) == 4);
