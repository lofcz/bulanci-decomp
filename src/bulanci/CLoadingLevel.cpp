#include "CLoadingLevel.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CStaticText.h"
#include "CProgressBar.h"

// !FUNC 0x0040dfb0 BEGIN
CLoadingLevel::CLoadingLevel() : CWindow(ViewRect(0, 0, 250, 75), true) {
    CDSView_AddChild(new CStaticText(CDSImage::Point(20, 20), gameTexts[GameText::LoadingLevel],
                                 2, CStaticText::ButtonFont), 0);
    progress = new CProgressBar(ViewRect(20, 50, bounds.right - 20, 55));
    CDSView_AddChild(progress, 0);
    EnableOptions(CenterHorizontally | CenterVertically);
}
// !FUNC 0x0040dfb0 END

// !FUNC 0x0040e100 BEGIN
ClassRegEntry* CLoadingLevel::GetObjectClassTable() {
    return &loadingLevelClass;
}
// !FUNC 0x0040e100 END

// !FUNC 0x0040e110 BEGIN
// !FUNC 0x0040e110 END

// !FUNC 0x0040ef60 BEGIN
void* __cdecl CLoadingLevel::CreateObject() {
    return new CLoadingLevel;
}
// !FUNC 0x0040ef60 END

// !FUNC 0x0040abc0 BEGIN
void CLoadingLevel::SetProgress(uint bytesLoaded, uint totalBytes) {
    progress->StoreAndInvalidate(bytesLoaded, totalBytes);
}
// !FUNC 0x0040abc0 END

// !FUNC 0x0047b830 BEGIN
ClassRegEntry loadingLevelClass(CLoadingLevel::ClassId, &windowClass, CLoadingLevel::CreateObject);
// !FUNC 0x0047b830 END

// !FUNC 0x0047e100 BEGIN
// !FUNC 0x0047e100 END
