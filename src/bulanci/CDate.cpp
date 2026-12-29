#include "CDate.h"
#include "IDSStream.h"
#include "CDSSimpleException.h"

struct _SYSTEMTIME {
    WORD wYear, wMonth, wDayOfWeek, wDay, wHour, wMinute, wSecond, wMilliseconds;
};
extern "C" __declspec(dllimport) void __stdcall GetLocalTime(SYSTEMTIME* time);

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

// !FUNC 0x0042e6c0 BEGIN
/* 42E6C0-42E729 00069 */
void CTime::SetTime(int hour, int minute, int second, int millisecond) {
    if (hour < 0 || hour > 23 || minute < 0 || minute > 59 ||
        second < 0 || second > 59 || millisecond < 0 || millisecond > 999)
        CDSSimpleException::CDSSimpleException_Throw(7, 9);
    packedTime = (((((static_cast<uint>(hour) << 7) | (minute & 127)) << 7) |
                    (second & 127)) << 11) | (millisecond & 2047);
}
// !FUNC 0x0042e6c0 END

// !FUNC 0x0042e730 BEGIN
/* 42E730-42E76A 0003A */
int CTime::ToMilliseconds() const {
    int hours = static_cast<int>(packedTime) >> 25;
    int minutes = static_cast<int>(packedTime << 7) >> 25;
    int seconds = static_cast<int>(packedTime << 14) >> 25;
    int milliseconds = static_cast<int>(packedTime << 21) >> 21;
    return ((hours * 60 + minutes) * 60 + seconds) * 1000 + milliseconds;
}
// !FUNC 0x0042e730 END

// !FUNC 0x0042e850 BEGIN
/* 42E850-42E878 00028 */
CTime::CTime(const SYSTEMTIME& time) {
    SetTime(time.wHour, time.wMinute, time.wSecond, time.wMilliseconds);
}
// !FUNC 0x0042e850 END

// !FUNC 0x0042e880 BEGIN
/* 42E880-42E8A2 00022 */
CDate::CDate(const SYSTEMTIME& time) {
    SetDate(time.wYear, time.wMonth, time.wDay);
}
// !FUNC 0x0042e880 END

// !FUNC 0x0042e8b0 BEGIN
/* 42E8B0-42E8E3 00033 */
CDateTime CDateTime::LocalTime() {
    SYSTEMTIME now;
    GetLocalTime(&now);
    return CDateTime(now);
}
// !FUNC 0x0042e8b0 END
