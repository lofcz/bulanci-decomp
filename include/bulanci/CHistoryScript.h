#pragma once

#include "CDSScript.h"
#include "CDSResInfo.h"

class CDSView;

class CHistoryScript : public CDSScript, public IDSReferenced, public IDSResource {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink resourceLink;

    CDSView* pageView;

public:
    DS_DECLARE_CLASS(0x802);

    void SetPageView(CDSView* parent);
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    CHistoryScript();
    virtual ClassRegEntry* GetObjectClassTable();

private:
    static Opcode historyOpcodes[];

    static int AddChild(CDSScript* script);
    static int CreateLabel(CDSScript* script);
    static int CreateTextBox(CDSScript* script);
    static int CreateBitmapView(CDSScript* script);
    static int CreateMovieView(CDSScript* script);
};
C_ASSERT(sizeof(CHistoryScript) == 0x444);
