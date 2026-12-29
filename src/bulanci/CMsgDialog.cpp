#include "CMsgDialog.h"
#include "CDSApp.h"
#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"
#include "CButton.h"
#include "CStaticText.h"
#include "GameResource.h"
#include "CDSAudioBank.h"

ClassRegEntry messageDialogClass(CMsgDialog::ClassId, &windowClass, CMsgDialog::CreateObject);

ClassRegEntry* CMsgDialog::GetObjectClassTable() {
    return &messageDialogClass;
}

CMsgDialog::CMsgDialog(CDsString message, uint choice)
    : CWindow(ViewRect(0, 0, 0, 0), true) {
    const int horizontalMargin = 30;
    const int verticalMargin = 10;
    const int buttonRowHeight = 40;

    choice &= ButtonCount - 1;
    CStaticText* label = new CStaticText(IDSImage::Point(), message, 2, GameResource::ButtonFont);
    int height = label->Height();
    int width = label->Width();
    IDSImage::Point extent(width + 2 * horizontalMargin, height + 2 * verticalMargin + buttonRowHeight);
    IDSImage::Point corner(bounds.left + extent.x, bounds.top + extent.y);
    bounds.SetCorner(corner.x, corner.y);
    label->OffsetRectAndAdapt(horizontalMargin, verticalMargin);
    AddChild(label);

    static uint captionIds[ButtonCount] = {GameText::Ok, GameText::Cancel};
    static ushort commands[ButtonCount] = {CDSEventRecord::Accept, CDSEventRecord::Cancel};
    CButton* button = new CButton(IDSImage::Point(), gameTexts[captionIds[choice]], commands[choice],
                                  true, CDSAudioBank::IconClickSample, NULL);
    int buttonWidth = button->Width();
    button->SetPosition((width - buttonWidth + 2 * horizontalMargin) / 2, height + 2 * verticalMargin);
    AddChild(button);
    EnableOptions(CenterHorizontally | CenterVertically);
}

void* CMsgDialog::CreateObject() {
    return new CMsgDialog;
}

ushort CMsgDialog::ShowModal(CDsString text) {
    CMsgDialog dialog(text, OkButton);
    return dialog.DoModal(dsApp);
}
