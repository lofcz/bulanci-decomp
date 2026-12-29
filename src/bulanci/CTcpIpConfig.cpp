#include "CTcpIpConfig.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

// !PROLOGUE BEGIN
#include "CBulanci.h"
#include "CWindow.h"
#include "CDSView.h"
#include "CStaticText.h"
#include "CEdit.h"
#include "CButton.h"

static inline void SetArea(CDSRect& area, int x, int y, int width, int height) {
    area.right = x + width;
    area.bottom = y + height;
    area.left = x;
    area.top = y;
}
// !PROLOGUE END

// !FUNC 0x0047b530 BEGIN
ClassRegEntry tcpIpConfigClass(0x7e2, &DAT_004b335c, CTcpIpConfig::CreateObject);
// !FUNC 0x0047b530 END

// !FUNC 0x0047e000 BEGIN
// Generated cleanup for tcpIpConfigClass.
// !FUNC 0x0047e000 END

// !FUNC 0x0040c060 BEGIN
/* 40C060-40C2BB 0025B */
CTcpIpConfig::CTcpIpConfig() : CWindow(ViewRect(0, 0, 312, 160), true) {
    CDSView_AddChild(new CStaticText(ViewRect(20, 20, 292, 60), gameTexts[31], 1, 5, 0x100ae), 0);
    CDSView_AddChild(new CEdit(ViewRect(20, 70, 292, 60), 18, 2, 0, 0x100af), 0);
    CDSView_AddChild(new CButton(CDSImage::Point(73, 115), gameTexts[29], 0x8002, true, 20, 0), 0);
    CDSView_AddChild(new CButton(CDSImage::Point(163, 115), gameTexts[30], 0x8003, false, 20, 0), 0);

    SetArea(bounds, 300, 0, bounds.right - bounds.left, bounds.bottom - bounds.top);
    EnableOptions(CenterVertically);
}
// !FUNC 0x0040c060 END

// !FUNC 0x0040c2c0 BEGIN
/* 40C2C0-40C2C6 00006 */
ClassRegEntry* CTcpIpConfig::GetObjectClassTable() {
    return &tcpIpConfigClass;
}
// !FUNC 0x0040c2c0 END

// !FUNC 0x0040e810 BEGIN
void* CTcpIpConfig::CreateObject() {
    return new CTcpIpConfig;
}
// !FUNC 0x0040e810 END

