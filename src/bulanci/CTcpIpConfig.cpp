#include "CTcpIpConfig.h"
#include "DialogLayout.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDSAudioBank.h"
#include "CStaticText.h"
#include "CEdit.h"
#include "CButton.h"
#include "GameResource.h"

ClassRegEntry CTcpIpConfig::classInfo(ClassId, &CWindow::classInfo, CreateObject);

CTcpIpConfig::CTcpIpConfig() : CWindow(ViewRect(0, 0, DialogWidth, 160), true) {
    using namespace DialogLayout;
    typedef CDSImage::Point Point;
    const Point acceptPosition(73, 115);
    const int centered = CDSFont::TextStyle::Center | CDSFont::TextStyle::Middle;
    AddChild(new CStaticText(ViewRect(Margin, Margin, DialogWidth - Margin, 60), gameTexts[GameText::EnterAddress],
                             1, centered, GameResource::ButtonFont));
    AddChild(new CEdit(ViewRect(Margin, 70, DialogWidth - Margin, 60), MaxAddressLength,
                       2, CDSFont::TextStyle::Left, GameResource::DefaultFont));
    AddChild(new CButton(acceptPosition, gameTexts[GameText::Ok],
                         CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL));
    AddChild(new CButton(Point(acceptPosition.x + NetworkButtonSpacing, acceptPosition.y),
                         gameTexts[GameText::Cancel], CDSEventRecord::Cancel,
                         false, CDSAudioBank::IconClickSample, NULL));

    bounds.MoveTo(NetworkDialogX, 0);
    EnableOptions(CenterVertically);
}

ClassRegEntry* CTcpIpConfig::GetObjectClassTable() {
    return &classInfo;
}

void* CTcpIpConfig::CreateObject() {
    return new CTcpIpConfig;
}
