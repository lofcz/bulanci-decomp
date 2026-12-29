#pragma once

#include "CWindow.h"
#include "CVolume.h"

class CStaticText;

class CSetupDlg : public CWindow {
    enum { Midpoint = 50 };
    CVolume* balanceBar;
    CStaticText* balanceLabel;
public:
    enum { ClassId = 0x80a };
    static ClassRegEntry classInfo;
    int GetVolumeBinding() const { return balanceBar->Value(); }
    static void PreviewBalance(int balance) { CDSAudioPlayer::SetChannelBalance(balance); }

    CSetupDlg();
    virtual ClassRegEntry* GetObjectClassTable();
    void UpdateVolumeLabel(int balance);
    virtual void OnEvent(ushort message, uint first, uint second);

    void SetVolumeBinding(int balance);
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CSetupDlg) == 0x78);
