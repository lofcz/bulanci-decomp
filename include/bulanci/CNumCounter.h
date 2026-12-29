#ifndef _C_NUM_COUNTER
#define _C_NUM_COUNTER

#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "CDSView.h"

class CNumCounter : public CDSView, public IDSUpdated {
    CDSImage::RasterRef images[2];
    bool increasing;
    int value;
    int current[3];
    int target[3];

public:
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x00427020 BEGIN
    /* 427020 */ void UpdateDigit(int digit, bool* changed);
    // !DECL 0x00427020 END
    // !DECL 0x004270a0 BEGIN
    /* 4270A0 */ virtual void OnTimer(uint index);
    // !DECL 0x004270a0 END
    // !DECL 0x00427100 BEGIN
    void SetValue(int number, bool animate);
    // !DECL 0x00427100 END
    // !DECL 0x00427340 BEGIN
    /* 427340 */ CNumCounter();
    // !DECL 0x00427340 END
    // !DECL 0x004273e0 BEGIN
    /* 4273E0 */ virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004273e0 END
    // !DECL 0x004273f0 BEGIN
    // !DECL 0x004273f0 END
    // !DECL 0x00427400 BEGIN
    // !DECL 0x00427400 END
    // !DECL 0x00427410 BEGIN
    // !DECL 0x00427410 END
    // !DECL 0x00427420 BEGIN
    // !DECL 0x00427420 END
    // !DECL 0x00427430 BEGIN
    // !DECL 0x00427430 END
    // !DECL 0x00427740 BEGIN
    /* 427740 */ void CNumCounter_Render(uchar param_1);
    // !DECL 0x00427740 END
    // !DECL 0x00427a80 BEGIN
    static void* CreateObject();
    // !DECL 0x00427a80 END
    // !DECL 0x00427af0 BEGIN
    // !DECL 0x00427af0 END
    // !DECL 0x00427f70 BEGIN
    CNumCounter(int x, int y, int initialValue);
    // !DECL 0x00427f70 END
};

STATIC_ASSERT(sizeof(CNumCounter) == 0xa8);

#endif
