#ifndef BULANCI_CSCOREITEM_H
#define BULANCI_CSCOREITEM_H

#include "CDSChained.h"
#include "CDsString.h"
#include "ViewRect.h"

class CScoreItem : public CDSChained {
    friend class CLevelScore;
    CDsString name;
    int kills;
    int deaths;

public:
    enum { ClassId = 0x812, BoardLeft = 330 };
    enum Column { Rank, Name, Kills, Deaths, Difference, ColumnCount };

    int NetScore() const { return kills - deaths; }
    bool TiedWith(const CScoreItem& other) const { return deaths - kills == other.deaths - other.kills; }

    // !DECL 0x00409a60 BEGIN
    static void* CreateObject();
    // !DECL 0x00409a60 END
    // !DECL 0x00408f50 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00408f50 END
    // !DECL 0x00408f90 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00408f90 END
    // !DECL 0x004093a0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004093a0 END
    // !DECL 0x004093b0 BEGIN
    // !DECL 0x004093b0 END
    // !DECL 0x004093c0 BEGIN
    // !DECL 0x004093c0 END
    // !DECL 0x00409a90 BEGIN
    // !DECL 0x00409a90 END

    // !DECL 0x00409080 BEGIN
    bool Matches(const CScoreItem& other) const;
    // !DECL 0x00409080 END
    // !DECL 0x004096d0 BEGIN
    void AddScoreLabel(CDSView* parent, const int* column, ViewRect& rect,
        const CDsString& text, bool highlighted, bool centered);
    // !DECL 0x004096d0 END
    // !DECL 0x00409bc0 BEGIN
    void RenderHighScoreRow(CDSView* parent, const int* columns, ViewRect& rect, int rank, bool highlighted);
    // !DECL 0x00409bc0 END
};
STATIC_ASSERT(sizeof(CScoreItem) == 0x1c);

#endif
