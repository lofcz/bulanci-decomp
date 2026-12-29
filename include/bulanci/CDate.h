#ifndef BULANCI_CDATE_H
#define BULANCI_CDATE_H

#include <globals.h>

class IDSStream;

class CDate {
    uint packedDate;

public:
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

#endif
