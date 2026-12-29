#include "CDSStaticTexts.h"


// !FUNC 0x00428870 BEGIN
/* 428870-428876 00006 */
CDSClassRegistry* IDSTexts::GetInterfaceTypeInfo() {
    return &DAT_004b7c58;
}
// !FUNC 0x00428870 END

// !FUNC 0x00428880 BEGIN
/* 428880-428886 00006 */
ClassRegEntry* CDSStaticTexts::GetObjectClassTable() {
    return &DAT_004b7c60;
}
// !FUNC 0x00428880 END

// !FUNC 0x0042eeb0 BEGIN
/* 42EEB0-42EED7 00027 */
CDSStaticTexts* CDSStaticTexts::CreateObject() {
    return new CDSStaticTexts;
}
// !FUNC 0x0042eeb0 END

