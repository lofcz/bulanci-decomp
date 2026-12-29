#ifndef BULANCI_IDSSUBJECT_H
#define BULANCI_IDSSUBJECT_H

#include "CDSView.h"
#include "CDynPtrArray.h"

struct CDSClassRegistry;
extern CDSClassRegistry subjectInterface;

class __declspec(novtable) IDSSubject : public IDSInterface {
    CDynPtrArray observers;
public:
    // !DECL 0x00414c90 BEGIN
    /* 414C90 */ virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00414c90 END
    // !DECL 0x0042f5f0 BEGIN
    /* 42F5F0 */ void RemoveObserver(IDSEventHandler* observer);
    // !DECL 0x0042f5f0 END
    // !DECL 0x0042f620 BEGIN
    /* 42F620 */ void AddObserver(IDSEventHandler* observer);
    // !DECL 0x0042f620 END
    // !DECL 0x0042eff0 BEGIN
    /* 42EFF0 */ void BroadcastEvent(ushort message, uint first, uint second, IDSEventHandler* exclude);
    // !DECL 0x0042eff0 END
};
STATIC_ASSERT(sizeof(IDSSubject) == 0x14);

#endif
