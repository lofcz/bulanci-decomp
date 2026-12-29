#ifndef BULANCI_CDS_STRING_H
#define BULANCI_CDS_STRING_H

#include <globals.h>

// Copying a string operates on a single shared allocation handle (0x42d490).
class CDsString {
    struct Header;
    Header* data;
public:
    CDsString(const CDsString& other);
    ~CDsString();
};

STATIC_ASSERT(sizeof(CDsString) == 4);

#endif
