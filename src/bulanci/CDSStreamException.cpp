#include "CDSStreamException.h"
#include "GameText.h"
#include "CDSClassRegistry.h"
#include "IDSStream.h"

extern "C" __declspec(dllimport) DWORD __stdcall GetLastError();

// !FUNC 0x0047ca10 BEGIN
ClassRegEntry streamExceptionClass(CDSStreamException::ClassId, &exceptionClass,
    CDSStreamException::CreateObject);
// !FUNC 0x0047ca10 END

// !FUNC 0x0047e770 BEGIN
// !FUNC 0x0047e770 END

// !FUNC 0x0042ffe0 BEGIN
ClassRegEntry* CDSStreamException::GetObjectClassTable() {
    return &streamExceptionClass;
}
// !FUNC 0x0042ffe0 END

// !FUNC 0x00430000 BEGIN
// !FUNC 0x00430000 END

// !FUNC 0x004300f0 BEGIN
CDSStreamException::CDSStreamException(uint operation, IDSStream* stream)
    : CDSException(ErrorCode, GameText::FileError, true) {
    this->operation = operation;
    lastError = GetLastError();
    streamName = stream->GetStreamName();
}
// !FUNC 0x004300f0 END

// !FUNC 0x004301b0 BEGIN
CDSStreamException::CDSStreamException(uint operation, IDSStream* stream, DWORD error)
    : CDSException(ErrorCode, GameText::FileError, true) {
    this->operation = operation;
    lastError = error;
    streamName = stream->GetStreamName();
}
// !FUNC 0x004301b0 END

// !FUNC 0x00430360 BEGIN
const wchar_t* CDSStreamException::FormatMessage(const wchar_t* format) {
    if (lastError)
        systemMessage = CDsString::FromWin32Error(lastError);
    formattedMessage.Format(format, operation, streamName.Data(), systemMessage.Data());
    return formattedMessage.c_str();
}
// !FUNC 0x00430360 END

// !FUNC 0x00430a90 BEGIN
void* CDSStreamException::CreateObject() {
    return new CDSStreamException;
}
// !FUNC 0x00430a90 END

// !FUNC 0x00430b20 BEGIN
// !FUNC 0x00430b20 END
