#pragma once

#include "IDSInterface.h"

class CDSMouse : public CDSObject, public IDSReferenced {
    static CDSInterfaceLink referencedLink;

public:
    enum { ClassId = 0x1d };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual ClassRegEntry* GetObjectClassTable();

    virtual void Activate() {}
    virtual void Deactivate() {}
    virtual void Draw() {}
    virtual void Erase() {}

    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CDSMouse) == 0x0c);
