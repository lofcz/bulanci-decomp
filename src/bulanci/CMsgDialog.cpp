#include "CMsgDialog.h"
#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"
#include "CButton.h"
#include "CStaticText.h"
#include "CDSAudioBank.h"

// !FUNC 0x0047b5c0 BEGIN
ClassRegEntry messageDialogClass(CMsgDialog::ClassId, &windowClass, CMsgDialog::CreateObject);
// !FUNC 0x0047b5c0 END

// !FUNC 0x0047e030 BEGIN
// !FUNC 0x0047e030 END

// !FUNC 0x0040b760 BEGIN
ClassRegEntry* CMsgDialog::GetObjectClassTable() {
    return &messageDialogClass;
}
// !FUNC 0x0040b760 END

// !FUNC 0x0040be80 BEGIN
CMsgDialog::CMsgDialog(CDsString message, uint choice)
    : CWindow(ViewRect(0, 0, 0, 0), true) {
    const int horizontalMargin = 30;
    const int verticalMargin = 10;
    const int buttonRowHeight = 40;

    choice &= ButtonCount - 1;
    CStaticText* label = new CStaticText(IDSImage::Point(), message, 2, CStaticText::ButtonFont);
    int height = label->Height();
    int width = label->Width();
    IDSImage::Point extent(width + 2 * horizontalMargin, height + 2 * verticalMargin + buttonRowHeight);
    IDSImage::Point corner(bounds.left + extent.x, bounds.top + extent.y);
    bounds.SetCorner(corner.x, corner.y);
    label->OffsetRectAndAdapt(horizontalMargin, verticalMargin);
    CDSView_AddChild(label, NULL);

    static uint captionIds[ButtonCount] = {GameText::Ok, GameText::Cancel};
    static ushort commands[ButtonCount] = {CDSEventRecord::Accept, CDSEventRecord::Cancel};
    CButton* button = new CButton(IDSImage::Point(), gameTexts[captionIds[choice]], commands[choice],
                                  true, CDSAudioBank::IconClickSample, NULL);
    int buttonWidth = button->Width();
    button->SetPosition((width - buttonWidth + 2 * horizontalMargin) / 2, height + 2 * verticalMargin);
    CDSView_AddChild(button, NULL);
    EnableOptions(CenterHorizontally | CenterVertically);
}
// !FUNC 0x0040be80 END

// !FUNC 0x0040e780 BEGIN
void* CMsgDialog::CreateObject() {
    return new CMsgDialog;
}
// !FUNC 0x0040e780 END

// !FUNC 0x0040f2c0 BEGIN
ushort CMsgDialog::ShowModal(CDsString text) {
    CMsgDialog dialog(text, OkButton);
    return dialog.CDSView_DoModal(dsApp);
}
// !FUNC 0x0040f2c0 END

