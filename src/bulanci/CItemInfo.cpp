#include "CItemInfo.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b1d0 BEGIN
ClassRegEntry DAT_004b33b8(0x7dd, &DAT_004b7bfc, CItemInfo::CreateObject);
// !FUNC 0x0047b1d0 END

// !FUNC 0x0047dee0 BEGIN
// VC8 generates the exit callback for DAT_004b33b8.
// !FUNC 0x0047dee0 END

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
void* CItemInfo::CreateObject() {
    return new CItemInfo;
}
// !FUNC 0x00404c50 END

