#include "CLoadingLevel.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CStaticText.h"
#include "CProgressBar.h"

// !FUNC 0x0040dfb0 BEGIN
/* 40DFB0-40E0FD 0014D */
CLoadingLevel::CLoadingLevel() : CWindow(ViewRect(0, 0, 250, 75), true) {
    CDSView_AddChild(new CStaticText(CDSImage::Point(20, 20), gameTexts[77], 2, 0x100ae), 0);
    progress = new CProgressBar(ViewRect(20, 50, bounds.right - 20, 55));
    CDSView_AddChild(progress, 0);
    EnableOptions(12);
}
// !FUNC 0x0040dfb0 END

// !FUNC 0x0040e100 BEGIN
/* 40E100-40E106 00006 */
ClassRegEntry* CLoadingLevel::GetObjectClassTable() {
    return &loadingLevelClass;
}
// !FUNC 0x0040e100 END

// !FUNC 0x0040e110 BEGIN
// Implicit CLoadingLevel destructor delegates to CWindow.
// !FUNC 0x0040e110 END

// !FUNC 0x0040ef60 BEGIN
void* __cdecl CLoadingLevel::CreateObject() {
    return new CLoadingLevel;
}
// !FUNC 0x0040ef60 END

// !FUNC 0x0040abc0 BEGIN
void CLoadingLevel::SetProgress(uint value, uint maximum) {
    progress->StoreAndInvalidate(value, maximum);
}
// !FUNC 0x0040abc0 END

// !FUNC 0x0047b830 BEGIN
ClassRegEntry loadingLevelClass(0x7fe, &windowClass, CLoadingLevel::CreateObject);
// !FUNC 0x0047b830 END

// !FUNC 0x0047e100 BEGIN
// Compiler-generated cleanup for loadingLevelClass.
// !FUNC 0x0047e100 END
