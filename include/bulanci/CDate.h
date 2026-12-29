#ifndef BULANCI_C_DATE_H
#define BULANCI_C_DATE_H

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
    // !DECL 0x0042e880 BEGIN
    explicit CDate(const SYSTEMTIME& time);
    // !DECL 0x0042e880 END
    int Packed() const { return packedDate; }
    // !DECL 0x0042e680 BEGIN
    void Read(IDSStream* stream);
    // !DECL 0x0042e680 END
    // !DECL 0x0042e6a0 BEGIN
    void Write(IDSStream* stream) const;
    // !DECL 0x0042e6a0 END
    // !DECL 0x0042e630 BEGIN
    static bool IsLeapYear(int year);
    // !DECL 0x0042e630 END
    // !DECL 0x0042e7b0 BEGIN
    void SetDate(int year, int month, int day);
    // !DECL 0x0042e7b0 END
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
    // !DECL 0x0042e6c0 BEGIN
    void SetTime(int hour, int minute, int second, int millisecond);
    // !DECL 0x0042e6c0 END
    // !DECL 0x0042e730 BEGIN
    int ToMilliseconds() const;
    // !DECL 0x0042e730 END
    // !DECL 0x0042e850 BEGIN
    explicit CTime(const SYSTEMTIME& time);
    // !DECL 0x0042e850 END
};
STATIC_ASSERT(sizeof(CTime) == 4);

class CDateTime {
public:
    CTime time;
    CDate date;

    explicit CDateTime(const SYSTEMTIME& now) : time(now), date(now) {}
    // !DECL 0x0042e8b0 BEGIN
    static CDateTime LocalTime();
    // !DECL 0x0042e8b0 END
};
STATIC_ASSERT(sizeof(CDateTime) == 8);

#endif
