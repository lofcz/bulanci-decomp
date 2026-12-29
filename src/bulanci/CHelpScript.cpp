#include "CHelpScript.h"
#include "CHelpHistoryScript.h"
#include "CDSApp.h"
#include "CDSBitmap.h"
#include "CStaticText.h"
#include "CButton.h"
#include "CDSView.h"
#include "CDSAudioBank.h"

ClassRegEntry CHelpScript::classInfo(ClassId, &CDSScript::classInfo, CreateObject);

CDSInterfaceLink helpScriptReferenced(&CHelpScript::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CHelpScript, IDSReferenced>);

CDSInterfaceLink helpScriptResource(&CHelpScript::classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CHelpScript, IDSResource>);

extern "C" {
CDSScript::Opcode helpOpcodes[] = {
    &CHelpScript::CreateLabel,
    &CHelpScript::CreateTextBox,
    &CHelpScript::CreateBitmapView,
    &CHelpHistoryScript::SetTextColors,
    &CHelpHistoryScript::KeepFirst,
    &CHelpHistoryScript::SetBitmapOpacity,
    &CHelpScript::AddChild,
    &CHelpScript::CreateButton
};
}

CHelpScript::CHelpScript() : pageView(0) {
    InstallOpcodeTable(FirstCustomOpcode, helpOpcodes,
                                 sizeof(helpOpcodes) / sizeof(*helpOpcodes));
}

ClassRegEntry* CHelpScript::GetObjectClassTable() {
    return &classInfo;
}

int CHelpScript::CreateLabel(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    const wchar_t* text = stream.ReadPointer<const wchar_t>();
    uint charSpacing = stream.ReadSubExpr();
    CStaticText* widget = new CStaticText(CDSImage::Point(x, y), text, charSpacing, stream.ReadI32());
    return ScriptValue(widget);
}

int CHelpScript::CreateTextBox(CDSScript* script) {
    CDSScript& stream = *script;
    ViewRect area;
    area.topLeft.x = stream.ReadSubExpr();
    area.topLeft.y = stream.ReadSubExpr();
    area.bottomRight.x = stream.ReadSubExpr();
    area.bottomRight.y = stream.ReadSubExpr();
    const wchar_t* text = stream.ReadPointer<const wchar_t>();
    int charSpacing = stream.ReadSubExpr();
    uint fontId = stream.ReadI32();
    CStaticText* widget = new CStaticText(area, text, charSpacing, stream.ReadSubExpr(), fontId);
    return ScriptValue(widget);
}

int CHelpScript::CreateButton(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    const wchar_t* caption = stream.ReadPointer<const wchar_t>();
    ushort command = static_cast<ushort>(stream.ReadSubExpr());
    CButton* button = new CButton(CDSImage::Point(x, y), caption, command, false,
                                  CDSAudioBank::IconClickSample, 0);
    return ScriptValue(button);
}

int CHelpScript::CreateBitmapView(CDSScript* script) {
    CDSScript& stream = *script;
    CDSImage::Point origin;
    origin.x = stream.ReadSubExpr();
    origin.y = stream.ReadSubExpr();
    CDSImage::RasterRef image(dsApp->resources->GetResource(stream.ReadI32(), 0));
    return ScriptValue(new CDSBitmap(origin.x, origin.y, image));
}

int CHelpScript::AddChild(CDSScript* script) {
    CHelpScript* help = static_cast<CHelpScript*>(script);
    CDSView* child = help->ReadPointer<CDSView>();
    help->pageView->AddChild(child);
    return ScriptValue(child);
}

void CHelpScript::SetPageView(CDSView* parent) {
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
