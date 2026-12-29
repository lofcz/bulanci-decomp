#pragma once

#include "CDSScript.h"
#include "CDSResInfo.h"

extern ClassRegEntry helpScriptClass;

class CHelpScript : public CDSScript, public IDSReferenced, public IDSResource {
    CDSView* pageView;
public:
    enum { ClassId = 0x81c };

    static void* __cdecl CreateObject();
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    CHelpScript();
    virtual ClassRegEntry* GetObjectClassTable();
    static int HelpBuildStaticTextAuto(CDSScript* script);
    static int HelpBuildStaticTextSized(CDSScript* script);
    static int HelpBuildHelpButtonWidget(CDSScript* script);
    static int HelpBuildHelpBitmapWidget(CDSScript* script);

    static int HhAddChildToParentView(CDSScript* script);
    void SetBoundParentView(CDSView* parent);
};
STATIC_ASSERT(sizeof(CHelpScript) == 0x444);
