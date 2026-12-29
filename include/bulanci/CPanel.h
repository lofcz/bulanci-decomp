#ifndef BULANCI_CPANEL_H
#define BULANCI_CPANEL_H

#include "CDSView.h"
#include "CDSImage.h"
#include "GameEvent.h"

class CDSBitmap;
class CDsString;
class CNumCounter;

class CPanel : public CDSView {
    CGame* game;
    uchar playerCount;
    CDSImage::RasterRef weaponIcons[2];
    CShotCounter* ammoCounters[GameSlot::PlayerCount];
    CDSBitmap* weaponStrips[GameSlot::PlayerCount];
    CDSBitmap* eliminatedIndicators[GameSlot::PlayerCount];
    CNumCounter* scores[GameSlot::PlayerCount];
    CStaticText* timerLabel;
    CBulPicture* portraits[GameSlot::PlayerCount];
    CStaticText* names[GameSlot::PlayerCount];
    CStaticText* pauseLabels[GameSlot::PlayerCount];
    CBlackView* pauseCovers[GameSlot::PlayerCount];

public:
    enum { ClassId = 0x7ee };

    // !DECL 0x00427ba0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00427ba0 END
    // !DECL 0x004280f0 BEGIN
    explicit CPanel(CGame* owner);
    // !DECL 0x004280f0 END
    // !DECL 0x004276c0 BEGIN
    void UpdatePlayerScore(uchar slot, bool animate);
    // !DECL 0x004276c0 END
    // !DECL 0x00427710 BEGIN
    void SetRoundTimerText(const CDsString& text);
    // !DECL 0x00427710 END
    // !DECL 0x00427c90 BEGIN
    void UpdatePlayerAmmoStrip(CBulanek* actor);
    // !DECL 0x00427c90 END
    // !DECL 0x00426ce0 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x00426ce0 END
    // !DECL 0x00427510 BEGIN
    CPanel();
    // !DECL 0x00427510 END
    // !DECL 0x00427590 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00427590 END
    // !DECL 0x004275a0 BEGIN
    // !DECL 0x004275a0 END
    // !DECL 0x004275b0 BEGIN
    // !DECL 0x004275b0 END
    // !DECL 0x004275c0 BEGIN
    // !DECL 0x004275c0 END
    // !DECL 0x004275d0 BEGIN
    // !DECL 0x004275d0 END
    // !DECL 0x00427640 BEGIN
    virtual void OnShow(uchar shown);
    // !DECL 0x00427640 END
    // !DECL 0x00427c10 BEGIN
    // !DECL 0x00427c10 END
};

STATIC_ASSERT(sizeof(CPanel) == 0xfc);

#endif
