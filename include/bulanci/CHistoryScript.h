#pragma once

#include "CDSScript.h"
#include "CDSResInfo.h"

extern ClassRegEntry historyScriptClass;

class CHistoryScript : public CDSScript, public IDSReferenced, public IDSResource {
    CDSView* pageView;
public:
    enum { ClassId = 0x802 };

    static int HhAddChildToParentView(CDSScript* script);
    void SetBoundParentView(CDSView* parent);
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    CHistoryScript();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
    static int HhBuildStaticTextAuto(CDSScript* script);
    static int HhBuildStaticTextSized(CDSScript* script);
    static int HhBuildHistoryBitmapWidget(CDSScript* script);
    static int HBuildHistoryMovieWidget(CDSScript* script);
};
STATIC_ASSERT(sizeof(CHistoryScript) == 0x444);
