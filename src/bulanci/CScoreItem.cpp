#include "CScoreItem.h"
#include "CDSClassRegistry.h"
#include "IDSStream.h"
#include "CStaticText.h"

// !FUNC 0x0047b4d0 BEGIN
ClassRegEntry scoreItemClass(CScoreItem::ClassId, &chainedClass, CScoreItem::CreateObject);
// !FUNC 0x0047b4d0 END

// !FUNC 0x0047dfe0 BEGIN
// !FUNC 0x0047dfe0 END

// !FUNC 0x00408f50 BEGIN
void CScoreItem::Deserialize(IDSStream* stream) {
    name.Read(stream);
    stream->ReadBytes(&kills, sizeof(kills));
    stream->ReadBytes(&deaths, sizeof(deaths));
}
// !FUNC 0x00408f50 END

// !FUNC 0x00408f90 BEGIN
void CScoreItem::Serialize(IDSStream* stream) {
    name.Write(stream);
    stream->WriteBytes(&kills, sizeof(kills));
    stream->WriteBytes(&deaths, sizeof(deaths));
}
// !FUNC 0x00408f90 END

// !FUNC 0x004093a0 BEGIN
ClassRegEntry* CScoreItem::GetObjectClassTable() {
    return &scoreItemClass;
}
// !FUNC 0x004093a0 END

// !FUNC 0x004093b0 BEGIN
// !FUNC 0x004093b0 END

// !FUNC 0x004093c0 BEGIN
// !FUNC 0x004093c0 END

// !FUNC 0x00409a90 BEGIN
// !FUNC 0x00409a90 END

// !FUNC 0x00409080 BEGIN
bool CScoreItem::Matches(const CScoreItem& other) const {
    return other.deaths == deaths && other.kills == kills && !other.name.Compare(name);
}
// !FUNC 0x00409080 END

// !FUNC 0x00409a60 BEGIN
void* CScoreItem::CreateObject() {
    return new CScoreItem;
}
// !FUNC 0x00409a60 END

// !FUNC 0x004096d0 BEGIN
void CScoreItem::AddScoreLabel(CDSView* parent, const int* column, ViewRect& rect,
                               const CDsString& text, bool highlighted, bool centered) {
    int options = CDSFont::TextStyle::Middle;
    if (centered)
        options |= CDSFont::TextStyle::Center;
    rect.topLeft.x = BoardLeft + column[0];
    rect.bottomRight.x = BoardLeft + column[1];
    CStaticText* label = new CStaticText(rect, text, 1, options, CStaticText::DefaultFont);
    if (highlighted)
        label->customColor = true;
    parent->CDSView_AddChild(label, NULL);
}
// !FUNC 0x004096d0 END

// !FUNC 0x00409bc0 BEGIN
void CScoreItem::RenderHighScoreRow(CDSView* parent, const int* columns, ViewRect& rect, int rank, bool highlighted) {
    CDsString text;
    AddScoreLabel(parent, columns + 2 * Rank, rect, text.Assign(rank), highlighted, true);
    AddScoreLabel(parent, columns + 2 * Name, rect, name, highlighted, false);
    AddScoreLabel(parent, columns + 2 * Kills, rect, text.Assign(kills), highlighted, true);
    AddScoreLabel(parent, columns + 2 * Deaths, rect, text.Assign(deaths), highlighted, true);
    AddScoreLabel(parent, columns + 2 * Difference, rect, text.Assign(kills - deaths), highlighted, true);
}
// !FUNC 0x00409bc0 END
