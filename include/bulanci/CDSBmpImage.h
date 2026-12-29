#pragma once

#include "CDSImage.h"

class CDSBmpImage
    : public CDSObject,
      public IDSImage,
      public IDSReferenced,
      public IDSStreamable,
      public IDSResource {
    static CDSInterfaceLink imageLink;
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

public:
    enum { ClassId = 0x16 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);

    CDSBmpImage();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSBmpImage(const IDSImage::Point& size, CDSRasterBlit::Format type, bool packed);
    static void* __cdecl CreateObject();
};

C_ASSERT(sizeof(CDSBmpImage) == 0x60);
