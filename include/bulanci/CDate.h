#pragma once

#include <globals.h>

class IDSStream;
typedef struct _SYSTEMTIME SYSTEMTIME;

class CDate {
    enum { MaxYear = 99999, February = 2, MonthsPerYear = 12 };
    union {
        int packedDate;
        struct {
            int day : 6;
            int month : 5;
            int year : 21;
        };
    };
public:
    CDate() {}
    explicit CDate(const SYSTEMTIME& time);
    int Packed() const { return packedDate; }
    void Read(IDSStream* stream);
    void Write(IDSStream* stream) const;
    static bool IsLeapYear(int year);
    void SetDate(int year, int month, int day);
};
STATIC_ASSERT(sizeof(CDate) == 4);

class CTime {
    enum { HoursPerDay = 24, MinutesPerHour = 60, SecondsPerMinute = 60, MillisecondsPerSecond = 1000 };
    int millisecond : 11;
    int second : 7;
    int minute : 7;
    int hour : 7;
public:
    int Hour() const { return hour; }
    void SetTime(int hour, int minute, int second, int millisecond);
    int ToMilliseconds() const;
    explicit CTime(const SYSTEMTIME& time);
};
STATIC_ASSERT(sizeof(CTime) == 4);

class CDateTime {
public:
    CTime time;
    CDate date;

    explicit CDateTime(const SYSTEMTIME& now) : time(now), date(now) {}
    static CDateTime LocalTime();
};
STATIC_ASSERT(sizeof(CDateTime) == 8);
