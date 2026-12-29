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
    enum { ClassId = 0x812, BoardLeft = 330 };
    static ClassRegEntry classInfo;
    enum Column { Rank, Name, Kills, Deaths, Difference, ColumnCount };

    struct ColumnBounds {
        int left, right;
    };

    int NetScore() const { return kills - deaths; }
    bool TiedWith(const CScoreItem& other) const { return deaths - kills == other.deaths - other.kills; }

    static void* CreateObject();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
    virtual ClassRegEntry* GetObjectClassTable();

    bool Matches(const CScoreItem& other) const;
    void AddScoreLabel(CDSView* parent, const ColumnBounds& column, ViewRect& rect, const CDsString& text,
                       bool highlighted, bool centered);
    void RenderHighScoreRow(CDSView* parent, const ColumnBounds* columns, ViewRect& rect, int rank,
                            bool highlighted);
};
C_ASSERT(sizeof(CScoreItem) == 0x1c);
