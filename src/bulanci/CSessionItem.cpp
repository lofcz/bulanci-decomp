#include "CSessionItem.h"
#include "CDSClassRegistry.h"

extern ClassRegEntry listBoxItemClass;

// !FUNC 0x0047b590 BEGIN
ClassRegEntry sessionItemClass(CSessionItem::ClassId, &listBoxItemClass, CSessionItem::CreateObject);
// !FUNC 0x0047b590 END

// !FUNC 0x0047e020 BEGIN
// !FUNC 0x0047e020 END

// !FUNC 0x0040b770 BEGIN
ClassRegEntry* CSessionItem::GetObjectClassTable() {
    return &sessionItemClass;
}
// !FUNC 0x0040b770 END

// !FUNC 0x0040e8b0 BEGIN
CSessionItem::CSessionItem(const CDSDirectPlay::Session* session)
    : CListBoxItem(CDsShortWideConversion(session->name).text), sessionGuid(session->instance) {
}
// !FUNC 0x0040e8b0 END

// !FUNC 0x0040e880 BEGIN
void* CSessionItem::CreateObject() {
    return new CSessionItem;
}
// !FUNC 0x0040e880 END
