#pragma once

#include "IDSEventHandler.h"
#include "CDynPtrArray.h"

class __declspec(novtable) IDSSubject : public IDSInterface {
    CDynPtrArray observers;

public:
    DS_DECLARE_INTERFACE(3);

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    void RemoveObserver(IDSEventHandler* observer);
    void AddObserver(IDSEventHandler* observer);
    void BroadcastEvent(ushort message, uint first, uint second, IDSEventHandler* exclude);
};

C_ASSERT(sizeof(IDSSubject) == 0x14);
