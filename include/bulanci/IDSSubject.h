#pragma once

#include "CDSView.h"
#include "CDynPtrArray.h"

struct CDSClassRegistry;
extern CDSClassRegistry subjectInterface;

class __declspec(novtable) IDSSubject : public IDSInterface {
    CDynPtrArray observers;
public:
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    void RemoveObserver(IDSEventHandler* observer);
    void AddObserver(IDSEventHandler* observer);
    void BroadcastEvent(ushort message, uint first, uint second, IDSEventHandler* exclude);
};
STATIC_ASSERT(sizeof(IDSSubject) == 0x14);
