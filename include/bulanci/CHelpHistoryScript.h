#pragma once

#include <globals.h>

class CDSScript;

class CHelpHistoryScript {
public:
    static int KeepFirst(CDSScript* script);
    static int SetTextColors(CDSScript* script);
    static int SetBitmapOpacity(CDSScript* script);
};
