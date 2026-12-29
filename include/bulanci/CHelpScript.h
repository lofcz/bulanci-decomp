#ifndef BULANCI_C_HELP_SCRIPT_H
#define BULANCI_C_HELP_SCRIPT_H

#include "CDSScript.h"
#include "CDSResInfo.h"

extern ClassRegEntry helpScriptClass;

class CHelpScript : public CDSScript, public IDSReferenced, public IDSResource {
    CDSView* pageView;

public:
    enum { ClassId = 0x81c };

    // !DECL 0x00421830 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00421830 END
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    // !DECL 0x004215e0 BEGIN
    CHelpScript();
    // !DECL 0x004215e0 END
    // !DECL 0x00421680 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00421680 END
    // !DECL 0x00421690 BEGIN
    // !DECL 0x00421690 END
    // !DECL 0x004216a0 BEGIN
    // !DECL 0x004216a0 END
    // !DECL 0x004216b0 BEGIN
    // !DECL 0x004216b0 END
    // !DECL 0x004216f0 BEGIN
    // !DECL 0x004216f0 END
    // !DECL 0x00421920 BEGIN
    // !DECL 0x00421920 END
    // !DECL 0x00421940 BEGIN
    static int HelpBuildStaticTextAuto(CDSScript* script);
    // !DECL 0x00421940 END
    // !DECL 0x00421a00 BEGIN
    static int HelpBuildStaticTextSized(CDSScript* script);
    // !DECL 0x00421a00 END
    // !DECL 0x00421af0 BEGIN
    static int HelpBuildHelpButtonWidget(CDSScript* script);
    // !DECL 0x00421af0 END
    // !DECL 0x004221a0 BEGIN
    static int HelpBuildHelpBitmapWidget(CDSScript* script);
    // !DECL 0x004221a0 END

    // !DECL 0x004217e0 BEGIN
    static int HhAddChildToParentView(CDSScript* script);
    // !DECL 0x004217e0 END
    // !DECL 0x00422620 BEGIN
    void SetBoundParentView(CDSView* parent);
    // !DECL 0x00422620 END
};
STATIC_ASSERT(sizeof(CHelpScript) == 0x444);

#endif
