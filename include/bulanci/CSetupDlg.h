#pragma once

#include "CWindow.h"
#include "CVolume.h"
#include "GameSound.h"

class CStaticText;

class CSetupDlg : public CWindow {
    enum { EqualMixPercent = 50 };

    static int MusicPercent(int balance) { return EqualMixPercent - balance; }
    static int EffectsPercent(int balance) { return EqualMixPercent + balance; }

    CVolume* balanceBar;
    CStaticText* balanceLabel;

public:
    enum { ClassId = 0x80a };
    static ClassRegEntry classInfo;
    int GetBalance() const { return balanceBar->Value(); }
    static void PreviewBalance(int balance) { GameSound::SetBalance(balance); }

    CSetupDlg();
    virtual ClassRegEntry* GetObjectClassTable();
    void UpdateVolumeLabel(int balance);
    virtual void OnEvent(ushort message, uint first, uint second);

    void SetBalance(int balance);
    static void* __cdecl CreateObject();
};
C_ASSERT(sizeof(CSetupDlg) == 0x78);
