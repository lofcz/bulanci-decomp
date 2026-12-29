#pragma once

#include <globals.h>

class IDSInterface;

class CDSObject {
public:
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSObject() {}
    virtual void ReleaseObject();
    IDSInterface* TryCast(uint interfaceId);
    IDSInterface* CheckedCast(uint interfaceId);
};
