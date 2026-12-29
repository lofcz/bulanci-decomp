#include "CScoreItem.h"
#include "GameResource.h"
#include "CDSClassRegistry.h"
#include "IDSStream.h"
#include "CStaticText.h"

ClassRegEntry scoreItemClass(CScoreItem::ClassId, &chainedClass, CScoreItem::CreateObject);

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
    return &scoreItemClass;
}

bool CScoreItem::Matches(const CScoreItem& other) const {
    return other.deaths == deaths && other.kills == kills && !other.name.Compare(name);
}

void* CScoreItem::CreateObject() {
    return new CScoreItem;
}

void CScoreItem::AddScoreLabel(CDSView* parent, const int* column, ViewRect& rect,
                               const CDsString& text, bool highlighted, bool centered) {
    int options = CDSFont::TextStyle::Middle;
    if (centered)
        options |= CDSFont::TextStyle::Center;
    rect.topLeft.x = BoardLeft + column[0];
    rect.bottomRight.x = BoardLeft + column[1];
    CStaticText* label = new CStaticText(rect, text, 1, options, GameResource::DefaultFont);
    if (highlighted)
        label->UseGlyphColors();
    parent->AddChild(label);
}

void CScoreItem::RenderHighScoreRow(CDSView* parent, const int* columns, ViewRect& rect, int rank, bool highlighted) {
    CDsString text;
    AddScoreLabel(parent, columns + 2 * Rank, rect, text.Assign(rank), highlighted, true);
    AddScoreLabel(parent, columns + 2 * Name, rect, name, highlighted, false);
    AddScoreLabel(parent, columns + 2 * Kills, rect, text.Assign(kills), highlighted, true);
    AddScoreLabel(parent, columns + 2 * Deaths, rect, text.Assign(deaths), highlighted, true);
    AddScoreLabel(parent, columns + 2 * Difference, rect, text.Assign(kills - deaths), highlighted, true);
}
