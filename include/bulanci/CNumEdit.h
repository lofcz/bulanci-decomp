#pragma once

#include "CEdit.h"

class CNumEdit : public CEdit {
    int minimum;
    int maximum;
    int value;

public:
    DS_DECLARE_CLASS(CNumEdit);
    CNumEdit() {}
    CNumEdit(ViewRect rect, int maxLength, int minimum, int maximum, uint charSpacing);
    virtual void SaveViewData(void* data);
    virtual bool CanLoseFocus(int reason);
    virtual bool AcceptText(CDsString text);
    void SetValue(int number);
    virtual bool OnChar(uchar character);
    virtual void LoadViewData(const void* data);
};
C_ASSERT(sizeof(CNumEdit) == 0xc4);
