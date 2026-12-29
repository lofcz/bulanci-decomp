#pragma once

#include "CDSImage.h"

extern ClassRegEntry bmpImageClass;

class CDSBmpImage : public CDSObject, public IDSImage, public IDSReferenced,
                    public IDSStreamable, public IDSResource {
public:
    enum { ClassId = 0x16 };

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);

    CDSBmpImage();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSBmpImage(const IDSImage::Point& size, int type, char packed);
    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CDSBmpImage) == 0x60);
