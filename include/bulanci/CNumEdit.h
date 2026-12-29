#pragma once

#include "CEdit.h"

class CNumEdit : public CEdit {
    int minimum;
    int maximum;
    int value;
public:
    enum { ClassId = 0x7f6 };
    static ClassRegEntry classInfo;
    CNumEdit() {}
    CNumEdit(ViewRect rect, int maxLength, int minimum, int maximum, uint charSpacing);
    virtual void SaveViewData(void* data);
    virtual bool CanLoseFocus(int reason);
    virtual bool AcceptText(CDsString text);
    virtual ClassRegEntry* GetObjectClassTable();
    void SetValue(int number);
    static void* __cdecl CreateObject();
    virtual bool OnChar(uchar character);
    virtual void LoadViewData(const void* data);
};
STATIC_ASSERT(sizeof(CNumEdit) == 0xc4);
