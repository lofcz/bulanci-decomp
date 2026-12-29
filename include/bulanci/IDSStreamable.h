#ifndef BULANCI_IDS_STREAMABLE_H
#define BULANCI_IDS_STREAMABLE_H

#include "IDSInterface.h"

class IDSStream;

class __declspec(novtable) IDSStreamable : public IDSInterface {
public:
    enum { InterfaceId = 6 };

    // !DECL 0x004011f0 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x004011f0 END

    virtual void Deserialize(IDSStream* stream) = 0;
    virtual void Serialize(IDSStream* stream) = 0;
};

#endif
