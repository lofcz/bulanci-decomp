#ifndef _C_D_S_BMP_IMAGE
#define _C_D_S_BMP_IMAGE

#include "CDSImage.h"

extern ClassRegEntry bmpImageClass;

class CDSBmpImage : public CDSObject, public IDSImage, public IDSReferenced,
                    public IDSStreamable, public IDSResource {
public:
    enum { ClassId = 0x16 };

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x004320c0 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x004320c0 END
    // !DECL 0x00432440 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00432440 END

    // !DECL 0x00432230 BEGIN
    CDSBmpImage();
    // !DECL 0x00432230 END
    // !DECL 0x00432290 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00432290 END
    // !DECL 0x004322a0 BEGIN
    // !DECL 0x004322a0 END
    // !DECL 0x004322b0 BEGIN
    // !DECL 0x004322b0 END
    // !DECL 0x004322c0 BEGIN
    // !DECL 0x004322c0 END
    // !DECL 0x004322e0 BEGIN
    // !DECL 0x004322e0 END
    // !DECL 0x00432330 BEGIN
    CDSBmpImage(const IDSImage::Point& size, int type, char packed);
    // !DECL 0x00432330 END
    // !DECL 0x004323d0 BEGIN
    // !DECL 0x004323d0 END
    // !DECL 0x004326e0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x004326e0 END
    // !DECL 0x00432700 BEGIN
    // !DECL 0x00432700 END
};

STATIC_ASSERT(sizeof(CDSBmpImage) == 0x60);
#endif
