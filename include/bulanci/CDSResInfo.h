#pragma once

#include "IDSStreamable.h"
#include "CDSClassRegistry.h"

class CDSResInfo;
class IDSStorage;

class __declspec(novtable) IDSResource : public IDSInterface {
    friend class CDSResInfo;
    CDSResInfo* info;

    void Attach(CDSResInfo* entry, IDSStorage* storage, CDSObject* resource);

protected:
    IDSStorage* GetStorage() const;

public:
    DS_DECLARE_INTERFACE(IDSResource);

    IDSResource() : info(0) {}
    ~IDSResource() { Detach(); }
    virtual bool RequiresSeparateStream();
    void Detach();
};

C_ASSERT(sizeof(IDSResource) == 8);

class CDSResInfo : public CDSObject, public IDSStreamable {
    friend class IDSResource;
    static CDSInterfaceLink streamableLink;

    uint resourceId;
    uint classId;
    IDSStorage* storage;
    CDSObject* cachedResource;

public:
    DS_DECLARE_CLASS(CDSResInfo);

    CDSResInfo() : storage(0), cachedResource(0) {}
    explicit CDSResInfo(uint key) : resourceId(key), classId(0), storage(0), cachedResource(0) {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    uint GetResourceId() const { return resourceId; }
    uint GetClassId() const { return classId; }
    bool IsCached() const { return cachedResource != 0; }
    CDSObject* RetainResource();
    CDSObject* LoadResource(IDSStream* stream, LONGLONG offset, LONGLONG length, IDSStorage* storage);

    virtual ~CDSResInfo();
    void DetachResource();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
};

C_ASSERT(sizeof(CDSResInfo) == 0x18);

inline IDSStorage* IDSResource::GetStorage() const {
    return info ? info->storage : 0;
}
