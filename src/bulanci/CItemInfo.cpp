#include "CItemInfo.h"

// !FUNC 0x00403500 BEGIN
/* 403500-403506 00006 */
char** CItemInfo::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b33b8);
}
// !FUNC 0x00403500 END

// !FUNC 0x00434b10 BEGIN
/* 434B10-434B13 00003 */
CItemInfo* CItemInfo::GetItem() {
    return this;
}
// !FUNC 0x00434b10 END

// !FUNC 0x00404c50 BEGIN
/* 404C50-404C70 00020 */
CItemInfo* CItemInfo::CreateObject() {
    return new CItemInfo;
}
// !FUNC 0x00404c50 END

