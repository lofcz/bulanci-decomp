#ifndef _C_BITMAP
#define _C_BITMAP

#include "CGameView.h"
#include "CDSBitmap.h"

class CBitmap : public CGameView, public IDSBitmap {
protected:
    // !DECL 0x00416510 BEGIN
    // Implicit destructor and interface adjustments.
    // !DECL 0x00416510 END
    // !DECL 0x00419070 BEGIN
    CBitmap();
    // !DECL 0x00419070 END
public:
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
	// !DECL 0x00419120 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00419120 END
    // !DECL 0x00419140 BEGIN
    // Implicit destructor and interface adjustments.
    // !DECL 0x00419140 END
    // !DECL 0x00419160 BEGIN
    // Implicit destructor and interface adjustments.
    // !DECL 0x00419160 END
    // !DECL 0x00419170 BEGIN
    // Implicit destructor and interface adjustments.
    // !DECL 0x00419170 END
    // !DECL 0x00419180 BEGIN
    // Implicit destructor and interface adjustments.
    // !DECL 0x00419180 END
    // !DECL 0x00419190 BEGIN
    // Implicit destructor and interface adjustments.
    // !DECL 0x00419190 END
    // !DECL 0x0041a780 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0041a780 END
    // !DECL 0x00419130 BEGIN
    virtual void Render();
    // !DECL 0x00419130 END
    // !DECL 0x004191a0 BEGIN
    CBitmap(int x, int y, CDSImage::Raster* source);
    // !DECL 0x004191a0 END
    // !DECL 0x00419280 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, uint time);
    // !DECL 0x00419280 END
};
STATIC_ASSERT(sizeof(CBitmap) == 0x98);

#endif
