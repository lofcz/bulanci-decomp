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
