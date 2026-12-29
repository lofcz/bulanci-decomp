#pragma once

#include "CDSView.h"
#include "CDSImage.h"
#include "GameEvent.h"

class CBlackView;
class CBulPicture;
class CBulanek;
class CDSBitmap;
class CDsString;
class CGame;
class CNumCounter;
class CShotCounter;
class CStaticText;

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
    static ClassRegEntry classInfo;

    static void* __cdecl CreateObject();
    explicit CPanel(CGame* owner);
    void UpdatePlayerScore(uchar slot, bool animate);
    void SetRoundTimerText(const CDsString& text);
    void UpdatePlayerAmmoStrip(CBulanek* actor);
    virtual void OnEvent(ushort message, uint first, uint second);
    CPanel();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnShow(bool shown);
};

STATIC_ASSERT(sizeof(CPanel) == 0xfc);
