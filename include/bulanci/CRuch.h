#ifndef _C_RUCH
#define _C_RUCH

#include "CDSView.h"
#include "CDSUpdatedItem.h"

class CRuch : public CDSView, public IDSUpdated {
public:
    enum { ClassId = 0x7d2 };

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x00423c20 BEGIN
    CRuch();
    // !DECL 0x00423c20 END
    // !DECL 0x00423d00 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00423d00 END
    // !DECL 0x00423d10 BEGIN
    // !DECL 0x00423d10 END
    // !DECL 0x00423d70 BEGIN
    // !DECL 0x00423d70 END
    // !DECL 0x00423d80 BEGIN
    // !DECL 0x00423d80 END
    // !DECL 0x00423d90 BEGIN
    // !DECL 0x00423d90 END
    // !DECL 0x00423da0 BEGIN
    // !DECL 0x00423da0 END
    // !DECL 0x00423dc0 BEGIN
    // !DECL 0x00423dc0 END
    // !DECL 0x00423de0 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00423de0 END
    // !DECL 0x00423e60 BEGIN
    virtual void Render();
    // !DECL 0x00423e60 END
    // !DECL 0x00423ea0 BEGIN
    void SetEnabled(bool enabled);
    // !DECL 0x00423ea0 END
    // !DECL 0x00424430 BEGIN
    static void* CreateObject();
    // !DECL 0x00424430 END
};

STATIC_ASSERT(sizeof(CRuch) == 0x80);

#endif
