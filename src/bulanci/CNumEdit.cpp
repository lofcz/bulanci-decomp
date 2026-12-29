#include "CControls.h"
#include "CDSClassRegistry.h"
#include "GameResource.h"

void CNumEdit::SaveViewData(void* data) {
    *static_cast<int*>(data) = value;
}

bool CNumEdit::CanLoseFocus(int reason) {
    if (IsVisible() && static_cast<ushort>(reason) == CDSEventRecord::Accept)
        return value >= minimum && value <= maximum;
    return true;
}

bool CNumEdit::AcceptText(CDsString proposed) {
    value = proposed.ToInt();
    return true;
}

ClassRegEntry* CNumEdit::GetObjectClassTable() {
    return &classInfo;
}

void CNumEdit::SetValue(int number) {
    CDsString formatted;
    formatted.Assign(number);
    SetText(formatted, true);
}

void* __cdecl CNumEdit::CreateObject() {
    return new CNumEdit;
}

CNumEdit::CNumEdit(ViewRect rect, int lengthLimit, int lower, int upper, uint charSpacing)
    : CEdit(rect, lengthLimit, charSpacing, CDSFont::TextStyle::Left, GameResource::DefaultFont) {
    EnableOptions(ValidateOnExit);
    value = minimum = lower;
    maximum = upper;
}

bool CNumEdit::OnChar(uchar character) {
    if (character >= '0' && character <= '9')
        return CEdit::OnChar(character);
    return false;
}

void CNumEdit::LoadViewData(const void* data) {
    SetValue(*static_cast<const int*>(data));
}

ClassRegEntry CNumEdit::classInfo(ClassId, &CEdit::classInfo, CreateObject);
