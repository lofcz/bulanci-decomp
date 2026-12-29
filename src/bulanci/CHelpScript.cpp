#include "CHelpScript.h"
#include "CHelpHistoryScript.h"
#include "CDSApp.h"
#include "CDSBitmap.h"
#include "CStaticText.h"
#include "CButton.h"
#include "CDSView.h"
#include "CDSAudioBank.h"

// !FUNC 0x0047bed0 BEGIN
ClassRegEntry helpScriptClass(CHelpScript::ClassId, &scriptClass, CHelpScript::CreateObject);
// !FUNC 0x0047bed0 END

// !FUNC 0x0047e350 BEGIN
// !FUNC 0x0047e350 END

// !FUNC 0x0047bf00 BEGIN
CDSInterfaceLink helpScriptReferenced(&helpScriptClass, &referencedInterface,
    CastClassInterface<CHelpScript, IDSReferenced>);
// !FUNC 0x0047bf00 END

// !FUNC 0x0047e360 BEGIN
// !FUNC 0x0047e360 END

// !FUNC 0x0047bf30 BEGIN
CDSInterfaceLink helpScriptResource(&helpScriptClass, &resourceInterface,
    CastClassInterface<CHelpScript, IDSResource>);
// !FUNC 0x0047bf30 END

// !FUNC 0x0047e370 BEGIN
// !FUNC 0x0047e370 END

extern "C" {
CDSScript::Opcode helpOpcodes[] = {
    &CHelpScript::HelpBuildStaticTextAuto,
    &CHelpScript::HelpBuildStaticTextSized,
    &CHelpScript::HelpBuildHelpBitmapWidget,
    &CHelpHistoryScript::HhSetStaticTextStyleAttrs,
    &CHelpHistoryScript::HhPassFirstSubExpr,
    &CHelpHistoryScript::HhSetByteFieldAt0x18,
    &CHelpScript::HhAddChildToParentView,
    &CHelpScript::HelpBuildHelpButtonWidget
};
}

// !FUNC 0x004215e0 BEGIN
CHelpScript::CHelpScript() : pageView(0) {
    CDSScript_InstallOpcodeTable(FirstCustomOpcode, helpOpcodes,
                                 sizeof(helpOpcodes) / sizeof(*helpOpcodes));
}
// !FUNC 0x004215e0 END

// !FUNC 0x00421680 BEGIN
ClassRegEntry* CHelpScript::GetObjectClassTable() {
    return &helpScriptClass;
}
// !FUNC 0x00421680 END

// !FUNC 0x00421690 BEGIN
// !FUNC 0x00421690 END

// !FUNC 0x004216a0 BEGIN
// !FUNC 0x004216a0 END

// !FUNC 0x004216b0 BEGIN
// !FUNC 0x004216b0 END

// !FUNC 0x004216f0 BEGIN
// !FUNC 0x004216f0 END

// !FUNC 0x00421920 BEGIN
// !FUNC 0x00421920 END

// !FUNC 0x00421940 BEGIN
int CHelpScript::HelpBuildStaticTextAuto(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    const wchar_t* text = reinterpret_cast<const wchar_t*>(stream.ReadSubExpr());
    uint charSpacing = stream.ReadSubExpr();
    CStaticText* widget = new CStaticText(CDSImage::Point(x, y), text, charSpacing, stream.ReadI32());
    return reinterpret_cast<int>(widget);
}
// !FUNC 0x00421940 END

// !FUNC 0x00421a00 BEGIN
int CHelpScript::HelpBuildStaticTextSized(CDSScript* script) {
    CDSScript& stream = *script;
    ViewRect area;
    area.topLeft.x = stream.ReadSubExpr();
    area.topLeft.y = stream.ReadSubExpr();
    area.bottomRight.x = stream.ReadSubExpr();
    area.bottomRight.y = stream.ReadSubExpr();
    const wchar_t* text = reinterpret_cast<const wchar_t*>(stream.ReadSubExpr());
    int charSpacing = stream.ReadSubExpr();
    uint fontId = stream.ReadI32();
    CStaticText* widget = new CStaticText(area, text, charSpacing, stream.ReadSubExpr(), fontId);
    return reinterpret_cast<int>(widget);
}
// !FUNC 0x00421a00 END

// !FUNC 0x00421af0 BEGIN
int CHelpScript::HelpBuildHelpButtonWidget(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    const wchar_t* caption = reinterpret_cast<const wchar_t*>(stream.ReadSubExpr());
    ushort command = static_cast<ushort>(stream.ReadSubExpr());
    CButton* button = new CButton(CDSImage::Point(x, y), caption, command, false,
                                  CDSAudioBank::IconClickSample, 0);
    return reinterpret_cast<int>(button);
}
// !FUNC 0x00421af0 END

// !FUNC 0x004221a0 BEGIN
int CHelpScript::HelpBuildHelpBitmapWidget(CDSScript* script) {
    CDSScript& stream = *script;
    CDSImage::Point origin;
    origin.x = stream.ReadSubExpr();
    origin.y = stream.ReadSubExpr();
    CDSImage::RasterRef image(dsApp->resources->GetResource(stream.ReadI32(), 0));
    return reinterpret_cast<int>(new CDSBitmap(origin.x, origin.y, image));
}
// !FUNC 0x004221a0 END

// !FUNC 0x004217e0 BEGIN
int CHelpScript::HhAddChildToParentView(CDSScript* script) {
    CHelpScript* help = static_cast<CHelpScript*>(script);
    CDSView* child = reinterpret_cast<CDSView*>(help->ReadSubExpr());
    help->pageView->CDSView_AddChild(child, 0);
    return reinterpret_cast<int>(child);
}
// !FUNC 0x004217e0 END

// !FUNC 0x00422620 BEGIN
void CHelpScript::SetBoundParentView(CDSView* parent) {
    pageView = parent;
}
// !FUNC 0x00422620 END

// !FUNC 0x00421830 BEGIN
void* __cdecl CHelpScript::CreateObject() {
    return new CHelpScript;
}
// !FUNC 0x00421830 END

CDSObject* CHelpScript::GetOwner() {
    return this;
}

void CHelpScript::ReleaseObject() {
    ReleaseRef();
}

