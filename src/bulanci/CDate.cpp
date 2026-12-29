#include "CDate.h"
#include "IDSStream.h"
#include "CDSSimpleException.h"

struct _SYSTEMTIME {
    WORD wYear, wMonth, wDayOfWeek, wDay;
    WORD wHour, wMinute, wSecond, wMilliseconds;
};
extern "C" __declspec(dllimport) void __stdcall GetLocalTime(SYSTEMTIME* time);

static int daysBeforeMonth[] = { 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365 };

bool CDate::IsLeapYear(int year) {
    return (year & 3) == 0 && (year % 100 != 0 || year % 400 == 0);
}

void CDate::Read(IDSStream* stream) {
    stream->ReadBytes(&packedDate, sizeof(packedDate));
}

void CDate::Write(IDSStream* stream) const {
    stream->WriteBytes(&packedDate, sizeof(packedDate));
}

void CDate::SetDate(int year, int month, int day) {
    if (year < -MaxYear || year > MaxYear || month < 1 || month > MonthsPerYear || day < 1)
        CDSSimpleException::CDSSimpleException_Throw(CDSSimpleException::InvalidTime, GameText::InvalidTime);
    int daysInMonth = daysBeforeMonth[month] - daysBeforeMonth[month - 1];
    if (day == 29 && month == February && IsLeapYear(year))
        ++daysInMonth;
    if (day > daysInMonth)
        CDSSimpleException::CDSSimpleException_Throw(CDSSimpleException::InvalidTime, GameText::InvalidTime);
    this->year = year;
    this->month = month;
    this->day = day;
}

void CTime::SetTime(int hour, int minute, int second, int millisecond) {
    if (hour < 0 || hour > HoursPerDay - 1 || minute < 0 || minute > MinutesPerHour - 1 ||
        second < 0 || second > SecondsPerMinute - 1 || millisecond < 0 || millisecond > MillisecondsPerSecond - 1)
        CDSSimpleException::CDSSimpleException_Throw(CDSSimpleException::InvalidTime, GameText::InvalidTime);
    this->hour = hour;
    this->minute = minute;
    this->second = second;
    this->millisecond = millisecond;
}

int CTime::ToMilliseconds() const {
    int minutes = hour * MinutesPerHour + minute;
    int seconds = minutes * SecondsPerMinute + second;
    return seconds * MillisecondsPerSecond + millisecond;
}

CTime::CTime(const SYSTEMTIME& time) {
    SetTime(time.wHour, time.wMinute, time.wSecond, time.wMilliseconds);
}

CDate::CDate(const SYSTEMTIME& time) {
    SetDate(time.wYear, time.wMonth, time.wDay);
}

CDateTime CDateTime::LocalTime() {
    SYSTEMTIME now;
    GetLocalTime(&now);
    return CDateTime(now);
}
