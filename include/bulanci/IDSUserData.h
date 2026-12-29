#pragma once

#include "IDSInterface.h"

class __declspec(novtable) IDSUserData : public IDSInterface {
public:
    DS_DECLARE_INTERFACE(IDSUserData);

protected:
    IDSUserData() : userData(0) {}
    uint userData;
};

C_ASSERT(sizeof(IDSUserData) == 8);
