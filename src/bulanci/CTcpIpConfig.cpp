#include "CTcpIpConfig.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDSAudioBank.h"
#include "CStaticText.h"
#include "CEdit.h"
#include "CButton.h"
#include "GameResource.h"

ClassRegEntry tcpIpConfigClass(CTcpIpConfig::ClassId, &windowClass, CTcpIpConfig::CreateObject);

CTcpIpConfig::CTcpIpConfig() : CWindow(ViewRect(0, 0, 312, 160), true) {
    const int centered = CDSFont::TextStyle::Center | CDSFont::TextStyle::Middle;
    AddChild(new CStaticText(ViewRect(20, 20, 292, 60), gameTexts[GameText::EnterAddress],
                                    1, centered, GameResource::ButtonFont), 0);
    AddChild(new CEdit(ViewRect(20, 70, 292, 60), MaxAddressLength,
                              2, CDSFont::TextStyle::Left, GameResource::DefaultFont), 0);
    AddChild(new CButton(CDSImage::Point(73, 115), gameTexts[GameText::Ok],
                                CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL), 0);
    AddChild(new CButton(CDSImage::Point(163, 115), gameTexts[GameText::Cancel],
                                CDSEventRecord::Cancel, false, CDSAudioBank::IconClickSample, NULL), 0);

    bounds.MoveTo(300, 0);
    EnableOptions(CenterVertically);
}

ClassRegEntry* CTcpIpConfig::GetObjectClassTable() {
    return &tcpIpConfigClass;
}

void* CTcpIpConfig::CreateObject() {
    return new CTcpIpConfig;
}
