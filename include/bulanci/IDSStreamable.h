#pragma once

#include "IDSInterface.h"

class IDSStream;

class __declspec(novtable) IDSStreamable : public IDSInterface {
public:
    DS_DECLARE_INTERFACE(IDSStreamable);

    virtual void Deserialize(IDSStream* stream) = 0;
    virtual void Serialize(IDSStream* stream) = 0;
};
