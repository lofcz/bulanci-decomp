#pragma once

#include "CDSException.h"
#include "CDsString.h"

class CDSDirectXException : public CDSException {
public:
    enum { ClassId = 0x1b };
    static ClassRegEntry classInfo;
    enum Context { DirectDraw, DirectSound, DirectPlay };

private:
    CDsString message;
    Context context;
    HRESULT result;

    static bool IsKnownContext(Context subsystem) {
        switch (subsystem) {
        case DirectDraw:
            return true;
        case DirectSound:
            return true;
        case DirectPlay:
            return true;
        default:
            return false;
        }
    }

    CDSDirectXException() : CDSException() {}
    CDSDirectXException(Context subsystem, HRESULT hr)
        : CDSException(DirectXError, GameText::DirectXError, true), context(subsystem), result(hr) {}

public:
    virtual CDSObject* GetOwner() { return this; }
    static const wchar_t* LookupHResultName(HRESULT result);
    static const wchar_t* ResolveMessage(Context context, HRESULT result);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual const wchar_t* FormatMessage(const wchar_t* format);
    static void ThrowFromHResult(Context context, HRESULT result);
    static void* __cdecl CreateObject();
};

C_ASSERT(sizeof(CDSDirectXException) == 0x48);
