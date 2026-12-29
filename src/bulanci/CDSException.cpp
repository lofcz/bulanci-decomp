#include "CDSException.h"

extern "C" const CDSObject::Vtable CDSException_vftable;

// !FUNC 0x0042fff0 BEGIN
/* 42FFF0-430000 00010 */
void CDSException::CDSException_ReleaseViaFlag() {
    if (autoDelete)
        objectVtable->destroy(this, 1);
}
// !FUNC 0x0042fff0 END

// !FUNC 0x00434a10 BEGIN
/* 434A10-434A28 00018 */
CDSException* CDSException::CDSException_InitBaseFields() {
    objectVtable = &CDSException_vftable;
    errorCode = 0;
    autoDelete = 1;
    cachedMessage = 0;
    messageIndex = 0;
    return this;
}
// !FUNC 0x00434a10 END

// !FUNC 0x00434a30 BEGIN
/* 434A30-434A36 00006 */
uchar* CDSException::CDSException_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b81c0);
}
// !FUNC 0x00434a30 END

// !FUNC 0x00434a40 BEGIN
/* 434A40-434A67 00027 */
CDSException* CDSException::CDSException_InitFields(uint code, uint index, uchar release) {
    objectVtable = &CDSException_vftable;
    errorCode = code;
    autoDelete = release;
    cachedMessage = 0;
    messageIndex = index;
    return this;
}
// !FUNC 0x00434a40 END

// !FUNC 0x00434ae0 BEGIN
/* 434AE0-434AFF 0001F */
void* CDSException::CDSException_DtorScalar(uchar flags) {
    objectVtable = &CDSObject_vftable;
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x00434ae0 END

// !FUNC 0x00434b80 BEGIN
/* 434B80-434BC9 00049 */
wchar_t* CDSException::CDSException_GetMessageW() { STUB_BODY(); return 0; }
// !FUNC 0x00434b80 END

// !FUNC 0x00448a6d BEGIN
/* 448A6D-448A97 0002A */
uchar CDSException::_purecall() { STUB_BODY(); return 0; }
// !FUNC 0x00448a6d END

// !FUNC 0x0044d39d BEGIN
/* 44D39D-44D3BB 0001E */
uint CDSException::_set_abort_behavior(uint param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0044d39d END

