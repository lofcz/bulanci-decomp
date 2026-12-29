#ifndef BULANCI_CDSMOUSE_H
#define BULANCI_CDSMOUSE_H

#include "IDSInterface.h"

class CDSMouse : public CDSObject, public IDSReferenced {
public:
    enum { ClassId = 0x1d };

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x00423b10 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00423b10 END
    // !DECL 0x00423b20 BEGIN
    // !DECL 0x00423b20 END

    virtual void Activate() {}
    virtual void Deactivate() {}
    virtual void Draw() {}
    virtual void Erase() {}

    // !DECL 0x0042aa30 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0042aa30 END
};
STATIC_ASSERT(sizeof(CDSMouse) == 0x0c);

#endif
