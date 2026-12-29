#include "CDate.h"
#include "IDSStream.h"
#include "CDSSimpleException.h"

static int daysBeforeMonth[] = { 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365 };

// !FUNC 0x0042e630 BEGIN
/* 42E630-42E677 00047 */
bool CDate::IsLeapYear(int year) {
    return (year & 3) == 0 && (year % 100 != 0 || year % 400 == 0);
}
// !FUNC 0x0042e630 END

// !FUNC 0x0042e680 BEGIN
void CDate::Read(IDSStream* stream) {
    stream->ReadBytes(&packedDate, sizeof(packedDate));
}
// !FUNC 0x0042e680 END

// !FUNC 0x0042e6a0 BEGIN
void CDate::Write(IDSStream* stream) const {
    stream->WriteBytes(&packedDate, sizeof(packedDate));
}
// !FUNC 0x0042e6a0 END

// !FUNC 0x0042e7b0 BEGIN
/* 42E7B0-42E841 00091 */
void CDate::SetDate(int year, int month, int day) {
    if (year < -99999 || year > 99999 || month < 1 || month > 12 || day < 1)
        CDSSimpleException::CDSSimpleException_Throw(7, 9);
    int days = daysBeforeMonth[month] - daysBeforeMonth[month - 1];
    if (day == 29 && month == 2 && IsLeapYear(year))
        ++days;
    if (day > days)
        CDSSimpleException::CDSSimpleException_Throw(7, 9);
    packedDate = (((static_cast<uint>(year) << 5) | (month & 31)) << 6) | (day & 63);
}
// !FUNC 0x0042e7b0 END
