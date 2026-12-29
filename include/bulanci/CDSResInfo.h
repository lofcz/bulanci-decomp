#ifndef BULANCI_CDS_RES_INFO_H
#define BULANCI_CDS_RES_INFO_H

#include "IDSStreamable.h"
#include "CDSClassRegistry.h"

class __declspec(novtable) IDSResource : public IDSInterface {
public:
    enum { InterfaceId = 9 };

    CDSResInfo* info;

    IDSResource() : info(0) {}
    ~IDSResource() { Detach(); }
    // !DECL 0x00409470 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00409470 END
    // !DECL 0x00409480 BEGIN
    virtual bool DefaultResourceFlag();
    // !DECL 0x00409480 END
    // !DECL 0x00434250 BEGIN
    void Detach();
    // !DECL 0x00434250 END
};

STATIC_ASSERT(sizeof(IDSResource) == 8);

class IDSStorage;

class CDSResInfo : public CDSObject, public IDSStreamable {
public:
    enum { ClassId = 0x58 };

    uint resourceKey;
    uint classId;
    IDSStorage* owner;
    CDSObject* resource;

    CDSResInfo() : owner(0), resource(0) {}
    explicit CDSResInfo(uint key) : resourceKey(key), classId(0), owner(0), resource(0) {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    void* GetKey() const { return reinterpret_cast<void*>(resourceKey); }
    uint GetType() const { return classId; }
    CDSObject* RetainResource();
    CDSObject* LoadResource(IDSStream* stream, longlong offset, longlong length, IDSStorage* storage);

    // !DECL 0x004339f0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004339f0 END
    // !DECL 0x00433a00 BEGIN
    // !DECL 0x00433a00 END
    // !DECL 0x00433a10 BEGIN
    virtual ~CDSResInfo();
    // !DECL 0x00433a10 END
    // !DECL 0x00433a70 BEGIN
    // !DECL 0x00433a70 END
    // !DECL 0x00434270 BEGIN
    void ReleaseEmbeddedResource();
    // !DECL 0x00434270 END
    // !DECL 0x00434290 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00434290 END
    // !DECL 0x004342c0 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x004342c0 END
    // !DECL 0x00434900 BEGIN
    static void* CreateObject();
    // !DECL 0x00434900 END
};

STATIC_ASSERT(sizeof(CDSResInfo) == 0x18);

#endif
