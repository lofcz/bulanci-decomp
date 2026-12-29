#include "CBlackView.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

DS_IMPLEMENT_CLASS(CBlackView, CDSView);

void CBlackView::Render() {
    dsApp->GetBackBuffer()->FillRect(&screenBounds, 0, opacity);
}
