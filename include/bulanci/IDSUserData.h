#pragma once

#include "IDSInterface.h"

class __declspec(novtable) IDSUserData : public IDSInterface {
public:
    enum { InterfaceId = 17 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();

protected:
    IDSUserData() : userData(0) {}
    uint userData;
};

C_ASSERT(sizeof(IDSUserData) == 8);
