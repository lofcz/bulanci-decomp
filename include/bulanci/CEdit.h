#pragma once

#include "CDSView.h"
#include "CDSUpdatedItem.h"
#include "CStaticText.h"
#include "ViewRect.h"

class CEdit : public CDSView, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    enum { BlinkTimer = 0, BlinkIntervalMs = 1000, NoCaret = -1 };
    enum { TextInset = 5, TextMargin = 15, EditHeight = 23, CaretPadding = 1, UnderlineHeight = 2 };

    void ResetBlink();
public:
    enum { ClassId = 0x7e1 };
    static ClassRegEntry classInfo;
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
protected:
    CStaticText::FontReference font;
    CStaticText::TextStyle style;
    CDsString text;
    int maxLength;
    bool showCaret;
    bool insertMode;
    CDSRect caretBounds;
    int caretPosition;
public:
    const CDsString& Text() const { return text; }
    virtual void OnTimer(uint index);
    virtual void SaveViewData(void* data);
    virtual uint GetViewDataSize();
    uint MeasureCharWidth(uchar character);
    CEdit();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CEdit();
    virtual void Render();
    virtual bool AcceptText(CDsString value);
    virtual CDsString CharacterText(uchar character);
    bool MoveCaret(int position);
    void RepositionCaret();
    virtual void OnEvent(ushort message, uint first, uint second);
    bool SetText(CDsString value, bool updateCaret);
    CEdit(ViewRect area, int maxLength, uint charSpacing, uint flags, uint fontId);

    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual bool OnChar(uchar character);
    virtual void LoadViewData(const void* data);
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CEdit) == 0xb8);
