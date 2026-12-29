#include "CDSStaticTexts.h"

// !PROLOGUE BEGIN
extern "C" const CDSObject::Vtable CDSStaticTexts_vftable;
extern "C" const void* const CDSStaticTexts_textsVftable[];
// !PROLOGUE END

// !FUNC 0x00428870 BEGIN
/* 428870-428876 00006 */
uchar* CDSStaticTexts::IDSTexts_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7c58);
}
// !FUNC 0x00428870 END

// !FUNC 0x00428880 BEGIN
/* 428880-428886 00006 */
uchar* CDSStaticTexts::CDSStaticTexts_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b7c60);
}
// !FUNC 0x00428880 END

// !FUNC 0x0042eeb0 BEGIN
/* 42EEB0-42EED7 00027 */
CDSStaticTexts* CDSStaticTexts::factory() {
    CDSStaticTexts* result = new CDSStaticTexts;
    if (result) {
        result->count = 0;
        result->texts = 0;
        result->objectVtable = &CDSStaticTexts_vftable;
        result->textsVtable = CDSStaticTexts_textsVftable;
        return result;
    }
    return 0;
}
// !FUNC 0x0042eeb0 END

