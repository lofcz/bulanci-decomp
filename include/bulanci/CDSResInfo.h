#pragma once

#include "IDSStreamable.h"
#include "CDSClassRegistry.h"

class CDSResInfo;

class __declspec(novtable) IDSResource : public IDSInterface {
public:
    enum { InterfaceId = 9 };
    static CDSClassRegistry interfaceInfo;

    CDSResInfo* info;

    IDSResource() : info(0) {}
    ~IDSResource() { Detach(); }
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual bool RequiresSeparateStream();
    void Detach();
};

STATIC_ASSERT(sizeof(IDSResource) == 8);

class IDSStorage;

class CDSResInfo : public CDSObject, public IDSStreamable {
    static CDSInterfaceLink streamableLink;

    uint resourceId;
    uint classId;

public:
    enum { ClassId = 0x58 };
    static ClassRegEntry classInfo;

    IDSStorage* owner;
    CDSObject* resource;

    CDSResInfo() : owner(0), resource(0) {}
    explicit CDSResInfo(uint key) : resourceId(key), classId(0), owner(0), resource(0) {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    uint GetResourceId() const { return resourceId; }
    uint GetClassId() const { return classId; }
    CDSObject* RetainResource();
    CDSObject* LoadResource(IDSStream* stream, longlong offset, longlong length, IDSStorage* storage);

    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSResInfo();
    void DetachResource();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CDSResInfo) == 0x18);
