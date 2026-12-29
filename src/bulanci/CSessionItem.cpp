#include "CSessionItem.h"

// !FUNC 0x0040b770 BEGIN
/* 40B770-40B776 00006 */
char** CSessionItem::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3510);
}
// !FUNC 0x0040b770 END

// !FUNC 0x0040e8b0 BEGIN
/* 40E8B0-40E97C 000CC */
CSessionItem::CSessionItem(const CDSDirectPlay::Session* session)
    : CListBoxItem(CDsShortWideConversion(session->name).text) {
    sessionGuid = session->instance;
}
// !FUNC 0x0040e8b0 END


// !FUNC 0x0040e880 BEGIN
/* 40E880-40E8A3 00023 */
void* CSessionItem::CreateObject() {
    return new CSessionItem;
}
// !FUNC 0x0040e880 END
