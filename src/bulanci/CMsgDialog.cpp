#include "CMsgDialog.h"
#include "CDSClassRegistry.h"
#include "CButton.h"
#include "CStaticText.h"

// !FUNC 0x0047b5c0 BEGIN
ClassRegEntry messageDialogClass(0x7e5, reinterpret_cast<ClassRegEntry*>(&DAT_004b335c),
    CMsgDialog::CreateObject);
// !FUNC 0x0047b5c0 END

// !FUNC 0x0047e030 BEGIN
// Compiler-generated cleanup for messageDialogClass.
// !FUNC 0x0047e030 END

// !FUNC 0x0040b760 BEGIN
/* 40B760-40B766 00006 */
char** CMsgDialog::GetObjectClassTable() {
    return reinterpret_cast<char**>(&messageDialogClass);
}
// !FUNC 0x0040b760 END

// !FUNC 0x0040be80 BEGIN
/* 40BE80-40C052 001D2 */
CMsgDialog::CMsgDialog(CDsString message, uint choice)
    : CWindow(ViewRect(0, 0, 0, 0), true) {
    choice &= 1;
    CStaticText* label = new CStaticText(CDSImage::Point(), message, 2, 0x100ae);
    const CDSRect& textBounds = label->GetBounds();
    int height = textBounds.bottom - textBounds.top;
    int width = textBounds.right - textBounds.left;
    CDSImage::Point extent(width + 60, height + 60);
    CDSImage::Point corner(bounds.left + extent.x, bounds.top + extent.y);
    bounds.right = corner.x;
    bounds.bottom = corner.y;
    label->OffsetRectAndAdapt(30, 10);
    CDSView_AddChild(label, 0);

    const uint* captionIds = reinterpret_cast<const uint*>(&DAT_004ae6f0);
    const ushort* commands = reinterpret_cast<const ushort*>(&DAT_004ae6f8);
    CButton* button = new CButton(CDSImage::Point(),
                                  PTR_PTR_004afbbc[captionIds[choice]],
                                  commands[choice], true, 20, 0);
    const CDSRect& buttonBounds = button->GetBounds();
    int buttonWidth = buttonBounds.right - buttonBounds.left;
    button->SetPosition((width - buttonWidth + 60) / 2, height + 20);
    CDSView_AddChild(button, 0);
    EnableOptions(CenterHorizontally | CenterVertically);
}
// !FUNC 0x0040be80 END

// !FUNC 0x0040e780 BEGIN
/* 40E780-40E80D 0008D */
void* CMsgDialog::CreateObject() {
    return new CMsgDialog;
}
// !FUNC 0x0040e780 END

// !FUNC 0x0040f2c0 BEGIN
ushort CMsgDialog::ShowModal(CDsString text) {
    CMsgDialog dialog(text, 0);
    return dialog.CDSView_DoModal(DAT_004b3b88);
}
// !FUNC 0x0040f2c0 END

