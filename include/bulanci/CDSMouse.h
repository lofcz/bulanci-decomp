#pragma once

#include "IDSInterface.h"

class CDSMouse : public CDSObject, public IDSReferenced {
    static CDSInterfaceLink referencedLink;

public:
    DS_DECLARE_CLASS(0x1d);

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual ClassRegEntry* GetObjectClassTable();

    virtual void Activate() {}
    virtual void Deactivate() {}
    virtual void Draw() {}
    virtual void Erase() {}
};
C_ASSERT(sizeof(CDSMouse) == 0x0c);
