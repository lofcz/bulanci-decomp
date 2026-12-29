#pragma once

#include "IDSEventHandler.h"
#include "CDynPtrArray.h"

class __declspec(novtable) IDSSubject : public IDSInterface {
    CDynPtrArray observers;
public:
    enum { InterfaceId = 3 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    void RemoveObserver(IDSEventHandler* observer);
    void AddObserver(IDSEventHandler* observer);
    void BroadcastEvent(ushort message, uint first, uint second, IDSEventHandler* exclude);
};

STATIC_ASSERT(sizeof(IDSSubject) == 0x14);
