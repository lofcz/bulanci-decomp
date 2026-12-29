#ifndef BULANCI_CMINA_H
#define BULANCI_CMINA_H

#include "CAnim.h"
#include "CDSUpdatedItem.h"

struct DangerZoneNode;

class CMina : public CAnim, public IDSUpdated {
    CBulanek* source;
    DangerZoneNode* zone;
    CGaming* zoneManager;
    bool armed;

public:
    enum { ClassId = 0x816 };

    CBulanek* GetSource() const { return source; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }

    // !DECL 0x00416790 BEGIN
    virtual void OnShow(uchar shown);
    // !DECL 0x00416790 END
    // !DECL 0x0041a990 BEGIN
    CMina();
    // !DECL 0x0041a990 END
    // !DECL 0x0041aa30 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0041aa30 END
    // !DECL 0x0041aa50 BEGIN
    // !DECL 0x0041aa50 END
    // !DECL 0x0041aa60 BEGIN
    // !DECL 0x0041aa60 END
    // !DECL 0x0041aa70 BEGIN
    // !DECL 0x0041aa70 END
    // !DECL 0x0041aa80 BEGIN
    // !DECL 0x0041aa80 END
    // !DECL 0x0041aa90 BEGIN
    // !DECL 0x0041aa90 END
    // !DECL 0x0041aaa0 BEGIN
    // !DECL 0x0041aaa0 END
    // !DECL 0x0041aab0 BEGIN
    // !DECL 0x0041aab0 END
    // !DECL 0x0041aac0 BEGIN
    // !DECL 0x0041aac0 END
    // !DECL 0x0041b210 BEGIN
    virtual void QueuePlayback(void* scheduler);
    // !DECL 0x0041b210 END
    // !DECL 0x0041bd90 BEGIN
    static void* CreateObject();
    // !DECL 0x0041bd90 END
    // !DECL 0x0041c010 BEGIN
    virtual ~CMina();
    // !DECL 0x0041c010 END
    // !DECL 0x0041c0d0 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x0041c0d0 END
    // !DECL 0x0041c530 BEGIN
    // !DECL 0x0041c530 END
    // !DECL 0x0041cb70 BEGIN
    explicit CMina(CBulanek* owner);
    // !DECL 0x0041cb70 END
    // !DECL 0x0041cce0 BEGIN
    CMina(CGaming* gaming, int x, int y);
    // !DECL 0x0041cce0 END
    // !DECL 0x0041e070 BEGIN
    bool ExplodeMine();
    // !DECL 0x0041e070 END
    // !DECL 0x0041efb0 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x0041efb0 END
};
STATIC_ASSERT(sizeof(CMina) == 0x118);

#endif
