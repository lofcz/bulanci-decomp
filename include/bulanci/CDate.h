#ifndef BULANCI_CDATE_H
#define BULANCI_CDATE_H

#include <globals.h>

class IDSStream;
typedef struct _SYSTEMTIME SYSTEMTIME;

class CDate {
    uint packedDate;

public:
    CDate() {}
    // !DECL 0x0042e880 BEGIN
    explicit CDate(const SYSTEMTIME& time);
    // !DECL 0x0042e880 END
    int Packed() const { return static_cast<int>(packedDate); }
    // !DECL 0x0042e680 BEGIN
    void Read(IDSStream* stream);
    // !DECL 0x0042e680 END
    // !DECL 0x0042e6a0 BEGIN
    void Write(IDSStream* stream) const;
    // !DECL 0x0042e6a0 END
    // !DECL 0x0042e630 BEGIN
    /* 42E630 */ static bool IsLeapYear(int year);
    // !DECL 0x0042e630 END
    // !DECL 0x0042e7b0 BEGIN
    /* 42E7B0 */ void SetDate(int year, int month, int day);
    // !DECL 0x0042e7b0 END
};
STATIC_ASSERT(sizeof(CDate) == 4);

class CTime {
    uint packedTime;

public:
    int Hour() const { return static_cast<int>(packedTime) >> 25; }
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
