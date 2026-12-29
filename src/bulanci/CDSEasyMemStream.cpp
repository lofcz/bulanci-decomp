#include "CDSEasyMemStream.h"

// !FUNC 0x00409170 BEGIN
/* 409170-4091EE 0007E */
CDSEasyMemStream::CDSEasyMemStream(int initialCapacity, int growthStep) {
    CDSEasyMemStream_InitBackingBuffer(initialCapacity, growthStep);
}
// !FUNC 0x00409170 END

// !FUNC 0x004091f0 BEGIN
/* 4091F0-4091F6 00006 */
char** CDSEasyMemStream::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7d34);
}
// !FUNC 0x004091f0 END

// !FUNC 0x00409200 BEGIN
/* 409200-409214 00014 */
void CDSEasyMemStream::Close() {
    ReleaseBackingBuffer();
    flags = Closed;
}
// !FUNC 0x00409200 END

// !FUNC 0x00409220 BEGIN
/* 409220-409225 00005 */
longlong CDSEasyMemStream::GetSize() {
    return size;
}
// !FUNC 0x00409220 END

// !FUNC 0x00409230 BEGIN
/* 409230-409235 00005 */
longlong CDSEasyMemStream::TellPosition() {
    return position;
}
// !FUNC 0x00409230 END

// !FUNC 0x00409270 BEGIN
/* 409270-4092E7 00077 */
CDSEasyMemStream::~CDSEasyMemStream() {
    ReleaseBackingBuffer();
}
// !FUNC 0x00409270 END

// !FUNC 0x004306c0 BEGIN
/* 4306C0-4306DE 0001E */
void CDSEasyMemStream::ReleaseBackingBuffer() {
    buffer.clear();
}
// !FUNC 0x004306c0 END

// !FUNC 0x004306e0 BEGIN
/* 4306E0-4307ED 0010D */
void CDSEasyMemStream::CDSEasyMemStream_EnsureCapacity(int required) { STUB_BODY(); }
// !FUNC 0x004306e0 END

// !FUNC 0x00430a40 BEGIN
/* 430A40-430A67 00027 */
CDsString CDSEasyMemStream::GetStreamName() {
    return CDsString(L"EasyMemoryStream");
}
// !FUNC 0x00430a40 END

// !FUNC 0x00430d60 BEGIN
/* 430D60-430DAE 0004E */
void CDSEasyMemStream::CDSEasyMemStream_InitBackingBuffer(int initialCapacity, int growthStep) {
    buffer.allocate(initialCapacity);
    capacity = initialCapacity;
    position = size = 0;
    start = 0;
    growth = growthStep;
    flags = 7;
}
// !FUNC 0x00430d60 END
