#pragma once

#include "CDSScript.h"

class CHelpHistoryScript {
public:
    static const wchar_t* ReadText(CDSScript& stream, int& charSpacing) {
        const wchar_t* text = stream.ReadPointer<const wchar_t>();
        charSpacing = stream.ReadSubExpr();
        return text;
    }

    static int KeepFirst(CDSScript* script);
    static int SetTextColors(CDSScript* script);
    static int SetBitmapOpacity(CDSScript* script);
};
