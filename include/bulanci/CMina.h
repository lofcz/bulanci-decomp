#pragma once

#include "CAnim.h"
#include "CDSUpdatedItem.h"

struct DangerZoneNode;

class CMina : public CAnim, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    CBulanek* source;
    DangerZoneNode* zone;
    CGaming* zoneManager;
    bool armed;
public:
    enum { ClassId = 0x816 };
    static ClassRegEntry classInfo;

    CBulanek* GetSource() const { return source; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }

    virtual void OnShow(uchar shown);
    CMina();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void QueuePlayback(CDynPtrArray* entries);
    static void* CreateObject();
    virtual ~CMina();
    virtual void OnTimer(uint index);
    explicit CMina(CBulanek* owner);
    CMina(CGaming* gaming, int x, int y);
    bool ExplodeMine();
    virtual void OnEvent(ushort message, uint first, uint second);
};
STATIC_ASSERT(sizeof(CMina) == 0x118);
