#include "CHelpScript.h"
#include "CHelpHistoryScript.h"
#include "CDSApp.h"
#include "CDSBitmap.h"
#include "CStaticText.h"
#include "CButton.h"
#include "CDSView.h"
#include "CDSAudioBank.h"

ClassRegEntry helpScriptClass(CHelpScript::ClassId, &scriptClass, CHelpScript::CreateObject);

CDSInterfaceLink helpScriptReferenced(&helpScriptClass, &referencedInterface,
    CastClassInterface<CHelpScript, IDSReferenced>);

CDSInterfaceLink helpScriptResource(&helpScriptClass, &resourceInterface,
    CastClassInterface<CHelpScript, IDSResource>);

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

CHelpScript::CHelpScript() : pageView(0) {
    CDSScript_InstallOpcodeTable(FirstCustomOpcode, helpOpcodes,
                                 sizeof(helpOpcodes) / sizeof(*helpOpcodes));
}

ClassRegEntry* CHelpScript::GetObjectClassTable() {
    return &helpScriptClass;
}

int CHelpScript::HelpBuildStaticTextAuto(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    const wchar_t* text = reinterpret_cast<const wchar_t*>(stream.ReadSubExpr());
    uint charSpacing = stream.ReadSubExpr();
    CStaticText* widget = new CStaticText(CDSImage::Point(x, y), text, charSpacing, stream.ReadI32());
    return reinterpret_cast<int>(widget);
}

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

int CHelpScript::HelpBuildHelpBitmapWidget(CDSScript* script) {
    CDSScript& stream = *script;
    CDSImage::Point origin;
    origin.x = stream.ReadSubExpr();
    origin.y = stream.ReadSubExpr();
    CDSImage::RasterRef image(dsApp->resources->GetResource(stream.ReadI32(), 0));
    return reinterpret_cast<int>(new CDSBitmap(origin.x, origin.y, image));
}

int CHelpScript::HhAddChildToParentView(CDSScript* script) {
    CHelpScript* help = static_cast<CHelpScript*>(script);
    CDSView* child = reinterpret_cast<CDSView*>(help->ReadSubExpr());
    help->pageView->CDSView_AddChild(child, 0);
    return reinterpret_cast<int>(child);
}

void CHelpScript::SetBoundParentView(CDSView* parent) {
    pageView = parent;
}

void* __cdecl CHelpScript::CreateObject() {
    return new CHelpScript;
}

CDSObject* CHelpScript::GetOwner() {
    return this;
}

void CHelpScript::ReleaseObject() {
    ReleaseRef();
}
