#pragma once

#include "CAnim.h"
#include "CDSUpdatedItem.h"

class CBulanek;
class CGaming;
struct DangerZoneNode;

class CMina : public CAnim, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    const CBulanek* placedBy;
    DangerZoneNode* zone;
    CGaming* zoneManager;
    bool armed;
public:
    enum { ClassId = 0x816 };
    static ClassRegEntry classInfo;

    bool WasPlacedBy(const CBulanek* actor) const { return placedBy == actor; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }

    virtual void OnShow(bool shown);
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
