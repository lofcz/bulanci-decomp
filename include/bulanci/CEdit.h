#ifndef _C_EDIT
#define _C_EDIT

#include "CDSView.h"
#include "CDSUpdatedItem.h"
#include "CStaticText.h"
#include "ViewRect.h"

class CEdit : public CDSView, public IDSUpdated {
    enum { BlinkTimer = 0, BlinkIntervalMs = 1000, NoCaret = -1 };
    enum { TextInset = 5, TextMargin = 15, EditHeight = 23, CaretPadding = 1, UnderlineHeight = 2 };

    void ResetBlink();

public:
    enum { ClassId = 0x7e1 };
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
    // !DECL 0x00403150 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00403150 END
    // !DECL 0x00403170 BEGIN
    virtual void SaveViewData(void* data);
    // !DECL 0x00403170 END
    // !DECL 0x00403190 BEGIN
    virtual uint GetViewDataSize();
    // !DECL 0x00403190 END
    // !DECL 0x00404530 BEGIN
    uint MeasureCharWidth(uchar character);
    // !DECL 0x00404530 END
    // !DECL 0x00404d10 BEGIN
    CEdit();
    // !DECL 0x00404d10 END
    // !DECL 0x00404dc0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00404dc0 END
    // !DECL 0x00404dd0 BEGIN
    // !DECL 0x00404dd0 END
    // !DECL 0x00404df0 BEGIN
    // !DECL 0x00404df0 END
    // !DECL 0x00406050 BEGIN
    virtual ~CEdit();
    // !DECL 0x00406050 END
    // !DECL 0x00406100 BEGIN
    virtual void Render();
    // !DECL 0x00406100 END
    // !DECL 0x00406270 BEGIN
    virtual bool AcceptText(CDsString value);
    // !DECL 0x00406270 END
    // !DECL 0x00406230 BEGIN
    virtual CDsString CharacterText(uchar character);
    // !DECL 0x00406230 END
    // !DECL 0x00406760 BEGIN
    // !DECL 0x00406760 END
    // !DECL 0x00406eb0 BEGIN
    bool MoveCaret(int position);
    // !DECL 0x00406eb0 END
    // !DECL 0x00407020 BEGIN
    void RepositionCaret();
    // !DECL 0x00407020 END
    // !DECL 0x00407040 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x00407040 END
    // !DECL 0x004070c0 BEGIN
    bool SetText(CDsString value, bool updateCaret);
    // !DECL 0x004070c0 END
    // !DECL 0x00407760 BEGIN
    CEdit(ViewRect area, int maxLength, uint charSpacing, uint flags, uint fontId);
    // !DECL 0x00407760 END

    // !DECL 0x004078f0 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x004078f0 END
    // !DECL 0x00407b40 BEGIN
    virtual bool CDSView_OnChar(uchar character);
    // !DECL 0x00407b40 END
    // !DECL 0x00407d20 BEGIN
    virtual void LoadViewData(const void* data);
    // !DECL 0x00407d20 END
    // !DECL 0x0040ba00 BEGIN
    // !DECL 0x0040ba00 END
    // !DECL 0x0040ba10 BEGIN
    // !DECL 0x0040ba10 END
    // !DECL 0x004066e0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x004066e0 END
};
STATIC_ASSERT(sizeof(CEdit) == 0xb8);

#endif
