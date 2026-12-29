#ifndef BULANCI_IDS_STREAMABLE_H
#define BULANCI_IDS_STREAMABLE_H

#include "IDSInterface.h"

class IDSStream;

// The type descriptor at 0x4ae210 occurs only in derived class hierarchies.
class __declspec(novtable) IDSStreamable : public IDSInterface {
public:
    virtual void Deserialize(IDSStream* stream) = 0;
    virtual void Serialize(IDSStream* stream) = 0;
};

#endif
