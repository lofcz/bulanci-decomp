#ifndef BULANCI_C_HISTORY_SCRIPT_H
#define BULANCI_C_HISTORY_SCRIPT_H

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
    // !DECL 0x004226c0 BEGIN
    CHistoryScript();
    // !DECL 0x004226c0 END
    // !DECL 0x00422760 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00422760 END
    // !DECL 0x00422780 BEGIN
    // !DECL 0x00422780 END
    // !DECL 0x00422790 BEGIN
    // !DECL 0x00422790 END
    // !DECL 0x004227a0 BEGIN
    // !DECL 0x004227a0 END
    // !DECL 0x004227b0 BEGIN
    // !DECL 0x004227b0 END
    // !DECL 0x004229b0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x004229b0 END
    // !DECL 0x00422ae0 BEGIN
    // !DECL 0x00422ae0 END
    // !DECL 0x00422b00 BEGIN
    static int HhBuildStaticTextAuto(CDSScript* script);
    // !DECL 0x00422b00 END
    // !DECL 0x00422bc0 BEGIN
    static int HhBuildStaticTextSized(CDSScript* script);
    // !DECL 0x00422bc0 END
    // !DECL 0x00423530 BEGIN
    static int HhBuildHistoryBitmapWidget(CDSScript* script);
    // !DECL 0x00423530 END
    // !DECL 0x00423820 BEGIN
    static int HBuildHistoryMovieWidget(CDSScript* script);
    // !DECL 0x00423820 END
};
STATIC_ASSERT(sizeof(CHistoryScript) == 0x444);

#endif
