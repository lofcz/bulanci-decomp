#include "CScoreItem.h"
#include "GameResource.h"
#include "CDSClassRegistry.h"
#include "IDSStream.h"
#include "CStaticText.h"

ClassRegEntry CScoreItem::classInfo(ClassId, &CDSChained::classInfo, CreateObject);

void CScoreItem::Deserialize(IDSStream* stream) {
    name.Read(stream);
    stream->ReadBytes(&kills, sizeof(kills));
    stream->ReadBytes(&deaths, sizeof(deaths));
}

void CScoreItem::Serialize(IDSStream* stream) {
    name.Write(stream);
    stream->WriteBytes(&kills, sizeof(kills));
    stream->WriteBytes(&deaths, sizeof(deaths));
}

ClassRegEntry* CScoreItem::GetObjectClassTable() {
    return &classInfo;
}

bool CScoreItem::Matches(const CScoreItem& other) const {
    return other.deaths == deaths && other.kills == kills && !other.name.Compare(name);
}

void* CScoreItem::CreateObject() {
    return new CScoreItem;
}

void CScoreItem::AddScoreLabel(CDSView* parent, const ColumnBounds& column, ViewRect& rect,
                               const CDsString& text, bool highlighted, bool centered) {
    int options = CDSFont::TextStyle::Middle;
    if (centered)
        options |= CDSFont::TextStyle::Center;
    rect.topLeft.x = BoardLeft + column.left;
    rect.bottomRight.x = BoardLeft + column.right;
    CStaticText* label = new CStaticText(rect, text, 1, options, GameResource::DefaultFont);
    if (highlighted)
        label->UseGlyphColors();
    parent->AddChild(label);
}

void CScoreItem::RenderHighScoreRow(CDSView* parent, const ColumnBounds* columns, ViewRect& rect, int rank,
                                    bool highlighted) {
    CDsString text;
    AddScoreLabel(parent, columns[Rank], rect, text.Assign(rank), highlighted, true);
    AddScoreLabel(parent, columns[Name], rect, name, highlighted, false);
    AddScoreLabel(parent, columns[Kills], rect, text.Assign(kills), highlighted, true);
    AddScoreLabel(parent, columns[Deaths], rect, text.Assign(deaths), highlighted, true);
    AddScoreLabel(parent, columns[Difference], rect, text.Assign(kills - deaths), highlighted, true);
}
