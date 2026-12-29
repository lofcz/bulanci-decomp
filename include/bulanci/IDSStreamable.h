#pragma once

#include "IDSInterface.h"

class IDSStream;

class __declspec(novtable) IDSStreamable : public IDSInterface {
public:
    enum { InterfaceId = 6 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();

    virtual void Deserialize(IDSStream* stream) = 0;
    virtual void Serialize(IDSStream* stream) = 0;
};
