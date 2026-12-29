#ifndef _C_D_S_BITMAP
#define _C_D_S_BITMAP

#include "ODSImage.h"
#include "CDSView.h"

class __declspec(novtable) IDSBitmap : public IDSInterface, public ODSImage {
    friend class IDSAnim;
    friend class CLevelScript;
    friend class CMenu;
    friend class CSpells;
protected:
    CDSView* imageOwner;
    CDSImage::RasterRef image;
public:
    enum { InterfaceId = 0x12 };

    IDSBitmap() : imageOwner(NULL) {}
    IDSImage* GetImage() const { return image; }
    // !DECL 0x0040b820 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x0040b820 END
    // !DECL 0x00418c00 BEGIN
    explicit IDSBitmap(CDSImage::Raster* source);
    // !DECL 0x00418c00 END
    // !DECL 0x004392e0 BEGIN
    virtual ~IDSBitmap();
    // !DECL 0x004392e0 END
    // !DECL 0x00439050 BEGIN
    void SetOwner(CDSView* owner);
    // !DECL 0x00439050 END
    // !DECL 0x00439100 BEGIN
    void SetImage(CDSImage::Raster* source);
    // !DECL 0x00439100 END
    // !DECL 0x00439010 BEGIN
    void SetPalette(const uint* palette);
    // !DECL 0x00439010 END
    // !DECL 0x00438f20 BEGIN
    virtual void OnDirty(CDSImage::Raster*, const RECT* areas, uint count);
    // !DECL 0x00438f20 END
    // !DECL 0x00438f60 BEGIN
    virtual void OnMove(CDSImage::Raster*, const CDSImage::Point* delta);
    // !DECL 0x00438f60 END
    // !DECL 0x004391d0 BEGIN
    virtual void OnTrackSwitch(IDSImage*, IDSImage* replacement);
    // !DECL 0x004391d0 END
    // !DECL 0x00439080 BEGIN
    void DrawImage();
    // !DECL 0x00439080 END
};
STATIC_ASSERT(sizeof(IDSBitmap) == 0x10);

class CDSBitmap : public CDSView, public IDSBitmap {
    friend class CMenu;
    friend class CSpells;
protected:
    // !DECL 0x004228f0 BEGIN
    CDSBitmap();
    // !DECL 0x004228f0 END
public:
    enum { ClassId = 0x32 };

    // !DECL 0x0040a7d0 BEGIN
    // !DECL 0x0040a7d0 END
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x0040b840 BEGIN
    virtual void Render();
    // !DECL 0x0040b840 END
    // !DECL 0x00422980 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00422980 END
    // !DECL 0x00422990 BEGIN
    // !DECL 0x00422990 END
    // !DECL 0x004274c0 BEGIN
    // !DECL 0x004274c0 END
    // !DECL 0x004274d0 BEGIN
    // !DECL 0x004274d0 END
    // !DECL 0x004274e0 BEGIN
    // !DECL 0x004274e0 END
    // !DECL 0x004274f0 BEGIN
    // !DECL 0x004274f0 END
    // !DECL 0x004393d0 BEGIN
    CDSBitmap(int x, int y, CDSImage::Raster* source);
    // !DECL 0x004393d0 END
    // !DECL 0x00439610 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00439610 END
};
STATIC_ASSERT(sizeof(CDSBitmap) == 0x78);

#endif
