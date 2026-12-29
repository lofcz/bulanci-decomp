#include "CDSStreamException.h"
#include "CDSClassRegistry.h"

ClassRegEntry streamExceptionClass(CDSStreamException::ClassId, &exceptionClass,
    CDSStreamException::CreateObject);

ClassRegEntry* CDSStreamException::GetObjectClassTable() {
    return &streamExceptionClass;
}

CDSStreamException::CDSStreamException(uint operation, IDSStream* stream)
    : CDSException(FileError, GameText::FileError, true), operation(operation), lastError(GetLastError()) {
    streamName = stream->GetStreamName();
}

CDSStreamException::CDSStreamException(uint operation, IDSStream* stream, DWORD error)
    : CDSException(FileError, GameText::FileError, true), operation(operation), lastError(error) {
    streamName = stream->GetStreamName();
}

const wchar_t* CDSStreamException::FormatMessage(const wchar_t* format) {
    if (lastError != ERROR_SUCCESS)
        systemMessage = CDsString::FromWin32Error(lastError);
    formattedMessage.Format(format, operation, streamName.Data(), systemMessage.Data());
    return formattedMessage.c_str();
}

void* CDSStreamException::CreateObject() {
    return new CDSStreamException;
}

void CDSStreamException::ThrowLastError(uint operation, IDSStream* stream) {
    throw new CDSStreamException(operation, stream);
}
