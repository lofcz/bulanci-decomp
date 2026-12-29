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
    DS_DECLARE_CLASS(CDSBmpImage);

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);

    CDSBmpImage();
    CDSBmpImage(const IDSImage::Point& size, CDSRasterBlit::Format type, bool packed);
};

C_ASSERT(sizeof(CDSBmpImage) == 0x60);
