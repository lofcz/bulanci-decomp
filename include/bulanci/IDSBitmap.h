#pragma once

#include "ODSImage.h"
#include "IDSInterface.h"

class CDSView;

class __declspec(novtable) IDSBitmap : public IDSInterface, public ODSImage {
    CDSView* imageOwner;
    CDSImage::RasterRef image;

public:
    enum { InterfaceId = 0x12 };
    static CDSClassRegistry interfaceInfo;

    IDSBitmap() : imageOwner(NULL) {}
    IDSImage* GetImage() const { return image; }
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    explicit IDSBitmap(CDSImage::Raster* source);
    virtual ~IDSBitmap();
    void SetOwner(CDSView* owner);
    void SetImage(CDSImage::Raster* source);
    void SetPalette(const uint* palette);
    virtual void OnDirty(CDSImage::Raster*, const RECT* areas, uint count);
    virtual void OnMove(CDSImage::Raster*, const CDSImage::Point* delta);
    virtual void OnTrackSwitch(IDSImage*, IDSImage* replacement);
    void DrawImage();
};
C_ASSERT(sizeof(IDSBitmap) == 0x10);
