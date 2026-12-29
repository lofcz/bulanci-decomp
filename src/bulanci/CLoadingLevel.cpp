#include "CLoadingLevel.h"
#include "GameResource.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CStaticText.h"
#include "CProgressBar.h"

CLoadingLevel::CLoadingLevel() : CWindow(ViewRect(0, 0, 250, 75), true) {
    AddChild(new CStaticText(CDSImage::Point(20, 20), gameTexts[GameText::LoadingLevel],
                             2, GameResource::ButtonFont));
    progress = new CProgressBar(ViewRect(20, 50, bounds.right - 20, 55));
    AddChild(progress);
    EnableOptions(CenterHorizontally | CenterVertically);
}

ClassRegEntry* CLoadingLevel::GetObjectClassTable() {
    return &loadingLevelClass;
}

void* __cdecl CLoadingLevel::CreateObject() {
    return new CLoadingLevel;
}

void CLoadingLevel::SetProgress(uint bytesLoaded, uint totalBytes) {
    progress->StoreAndInvalidate(bytesLoaded, totalBytes);
}

ClassRegEntry loadingLevelClass(CLoadingLevel::ClassId, &windowClass, CLoadingLevel::CreateObject);
