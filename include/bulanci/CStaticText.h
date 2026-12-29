#ifndef _C_STATIC_TEXT
#define _C_STATIC_TEXT

#include "CDSView.h"
#include "CDsString.h"
#include "CDSFont.h"
#include "ViewRect.h"

class CStaticText : public CDSView {
    friend class CPanel;
    friend class CScore;
    friend class CScoreItem;
public:
    enum FontResource { ButtonFont = 0x100ae, DefaultFont = 0x100af, MenuFont = 0x100b0 };

    static const wchar_t* DisplayText(const CDsString& text) {
        return text.Data() ? text.Data() : PTR_DAT_004ae414;
    }

    struct FontReference {
        CDSFont* value;
        FontReference() : value(0) {}
        ~FontReference() {
            if (value)
                value->ReleaseObject();
        }
    };

    typedef CDSFont::TextStyle TextStyle;

private:
    FontReference font;
    TextStyle style;
    CDsString label;
    uint styleColors[4];
    bool customColor;

public:
    // !DECL 0x00405370 BEGIN
    void SetLabel(CDsString text);
    // !DECL 0x00405370 END
    // !DECL 0x00405440 BEGIN
    void SetLayout(int charSpacing, int lineSpacing);
    // !DECL 0x00405440 END
    // !DECL 0x00406450 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00406450 END
    // !DECL 0x00403040 BEGIN
    void CStaticText_SetStyle(uint* colors, int count);
    // !DECL 0x00403040 END
    // !DECL 0x00404910 BEGIN
    CStaticText();
    // !DECL 0x00404910 END
    // !DECL 0x00404970 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00404970 END
    // !DECL 0x00404980 BEGIN
    // !DECL 0x00404980 END
    // !DECL 0x00404990 BEGIN
    // !DECL 0x00404990 END
    // !DECL 0x004049a0 BEGIN
    // !DECL 0x004049a0 END
    // !DECL 0x004052e0 BEGIN
    virtual ~CStaticText();
    // !DECL 0x004052e0 END
    // !DECL 0x004054d0 BEGIN
    virtual void Render();
    // !DECL 0x004054d0 END
    // !DECL 0x004064c0 BEGIN
    // !DECL 0x004064c0 END
    // !DECL 0x00406a50 BEGIN
    CStaticText(CDSImage::Point origin, CDsString text, uint charSpacing, uint fontId);
    // !DECL 0x00406a50 END
    // !DECL 0x00406ba0 BEGIN
    CStaticText(ViewRect area, CDsString text, int charSpacing, int options, uint fontId);
    // !DECL 0x00406ba0 END
};
STATIC_ASSERT(sizeof(CStaticText) == 0x98);

#endif
