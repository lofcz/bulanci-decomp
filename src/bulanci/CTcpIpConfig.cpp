#include "CTcpIpConfig.h"

// !PROLOGUE BEGIN
#include "CBulanci.h"
#include "CWindow.h"
#include "CDSView.h"
#include "CStaticText.h"
#include "CEdit.h"
#include "CButton.h"

#define g_pStaticTextsPool (*reinterpret_cast<const wchar_t***>(&PTR_PTR_004afbbc))

static inline void SetArea(CDSRect& area, int x, int y, int width, int height) {
    area.right = x + width;
    area.bottom = y + height;
    area.left = x;
    area.top = y;
}
// !PROLOGUE END

// !FUNC 0x0040c060 BEGIN
/* 40C060-40C2BB 0025B */
CTcpIpConfig::CTcpIpConfig() : CWindow(ViewRect(0, 0, 312, 160), true) {
    CDSView_AddChild(new CStaticText(ViewRect(20, 20, 292, 60), g_pStaticTextsPool[31], 1, 5, 0x100ae), 0);
    CDSView_AddChild(new CEdit(ViewRect(20, 70, 292, 60), 18, 2, 0, 0x100af), 0);
    CDSView_AddChild(new CButton(CDSImage::Point(73, 115), g_pStaticTextsPool[29], 0x8002, true, 20, 0), 0);
    CDSView_AddChild(new CButton(CDSImage::Point(163, 115), g_pStaticTextsPool[30], 0x8003, false, 20, 0), 0);

    SetArea(bounds, 300, 0, bounds.right - bounds.left, bounds.bottom - bounds.top);
    EnableOptions(CenterVertically);
}
// !FUNC 0x0040c060 END

// !FUNC 0x0040c2c0 BEGIN
/* 40C2C0-40C2C6 00006 */
uchar* CTcpIpConfig::CTcpIpConfig_GetTypeDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b34e8);
}
// !FUNC 0x0040c2c0 END

// !FUNC 0x0040e810 BEGIN
CTcpIpConfig* CTcpIpConfig::CreateObject() {
    return new CTcpIpConfig;
}
// !FUNC 0x0040e810 END

