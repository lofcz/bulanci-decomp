#pragma once

#include "CDSScript.h"
#include "CDSResInfo.h"

class CHelpScript : public CDSScript, public IDSReferenced, public IDSResource {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink resourceLink;

    CDSView* pageView;
public:
    enum { ClassId = 0x81c };
    static ClassRegEntry classInfo;

    static void* __cdecl CreateObject();
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    CHelpScript();
    virtual ClassRegEntry* GetObjectClassTable();
    static int CreateLabel(CDSScript* script);
    static int CreateTextBox(CDSScript* script);
    static int CreateButton(CDSScript* script);
    static int CreateBitmapView(CDSScript* script);

    static int AddChild(CDSScript* script);
    void SetPageView(CDSView* parent);
};
STATIC_ASSERT(sizeof(CHelpScript) == 0x444);
