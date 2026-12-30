#pragma once

#include "CDSChained.h"
#include "CDsString.h"
#include "ViewRect.h"

class CDSView;

class CScoreItem : public CDSChained {
    friend class CLevelScore;
    CDsString name;
    int kills;
    int deaths;

public:
    DS_DECLARE_CLASS(CScoreItem);
    enum { BoardLeft = 330 };
    enum Column { Rank, Name, Kills, Deaths, Difference, ColumnCount };

    struct ColumnBounds {
        int left, right;

        int LabelLeft() const { return BoardLeft + left; }
        int LabelRight() const { return BoardLeft + right; }
    };

    int NetScore() const { return kills - deaths; }
    bool TiedWith(const CScoreItem& other) const { return deaths - kills == other.deaths - other.kills; }

    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);

    bool Matches(const CScoreItem& other) const;
    void AddScoreLabel(CDSView* parent, const ColumnBounds& column, ViewRect& rect, const CDsString& text,
                       bool highlighted, bool centered);
    void RenderHighScoreRow(CDSView* parent, const ColumnBounds* columns, ViewRect& rect, int rank,
                            bool highlighted);
};
C_ASSERT(sizeof(CScoreItem) == 0x1c);
