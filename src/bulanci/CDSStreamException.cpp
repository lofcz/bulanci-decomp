#include "CDSStreamException.h"
#include "IDSStream.h"

extern "C" __declspec(dllimport) DWORD __stdcall GetLastError();

// !FUNC 0x0042ffe0 BEGIN
/* 42FFE0-42FFE6 00006 */
uchar* CDSStreamException::CDSStreamException_GetClassRegistry() {
    return &DAT_004b7ce8;
}
// !FUNC 0x0042ffe0 END

// !FUNC 0x00430000 BEGIN
CDSStreamException::~CDSStreamException() {}
// !FUNC 0x00430000 END

// !FUNC 0x004300f0 BEGIN
/* 4300F0-4301A6 000B6 */
CDSStreamException::CDSStreamException(uint operationCode, IDSStream* stream)
    : CDSTypedException(CDSStreamException_vftable, 5, 7, 1) {
    operation = operationCode;
    lastError = GetLastError();
    streamName = stream->GetStreamName();
}
// !FUNC 0x004300f0 END

// !FUNC 0x004301b0 BEGIN
/* 4301B0-430264 000B4 */
CDSStreamException::CDSStreamException(uint operationCode, IDSStream* stream, DWORD error)
    : CDSTypedException(CDSStreamException_vftable, 5, 7, 1) {
    operation = operationCode;
    lastError = error;
    streamName = stream->GetStreamName();
}
// !FUNC 0x004301b0 END

// !FUNC 0x00430360 BEGIN
wchar_t* CDSStreamException::FormatMessage(const wchar_t* format) {
    if (lastError)
        systemMessage = CDsString::FromWin32Error(lastError);
    formattedMessage.Format(format, operation, streamName.Data(), systemMessage.Data());
    return formattedMessage.Data() ? formattedMessage.Data() : *reinterpret_cast<wchar_t**>(&PTR_DAT_004afd3c);
}
// !FUNC 0x00430360 END

// !FUNC 0x00430a90 BEGIN
CDSStreamException* CDSStreamException::CDSStreamException_AllocateDefault() {
    return new CDSStreamException;
}
// !FUNC 0x00430a90 END

// !FUNC 0x00430b20 BEGIN
void* CDSStreamException::CDSStreamException_ScalarDeletingDtor(uint flags) {
    this->~CDSStreamException();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x00430b20 END

