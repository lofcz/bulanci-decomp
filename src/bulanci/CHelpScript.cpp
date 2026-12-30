#include "CHelpScript.h"
#include "CHelpHistoryScript.h"
#include "CDSApp.h"
#include "CDSBitmap.h"
#include "CStaticText.h"
#include "CButton.h"
#include "CDSView.h"
#include "GameSample.h"

DS_IMPLEMENT_CLASS(CHelpScript, CDSScript);
DS_IMPLEMENT_INTERFACE(CHelpScript, IDSReferenced, referencedLink);
DS_IMPLEMENT_INTERFACE(CHelpScript, IDSResource, resourceLink);

CDSScript::Opcode CHelpScript::helpOpcodes[] = {
    &CHelpScript::CreateLabel,
    &CHelpScript::CreateTextBox,
    &CHelpScript::CreateBitmapView,
    &CHelpHistoryScript::SetTextColors,
    &CHelpHistoryScript::KeepFirst,
    &CHelpHistoryScript::SetBitmapOpacity,
    &CHelpScript::AddChild,
    &CHelpScript::CreateButton
};

CHelpScript::CHelpScript() : pageView(NULL) {
    InstallOpcodeTable(FirstCustomOpcode, helpOpcodes, _countof(helpOpcodes));
}

int CHelpScript::CreateLabel(CDSScript* script) {
    CDSScript& stream = *script;
    POINT origin = stream.ReadPosition();
    int charSpacing;
    const wchar_t* text = CHelpHistoryScript::ReadText(stream, charSpacing);
    return ScriptValue(new CStaticText(CDSImage::Point(origin.x, origin.y), text,
                                       charSpacing, stream.ReadResourceId()));
}

int CHelpScript::CreateTextBox(CDSScript* script) {
    CDSScript& stream = *script;
    ViewRect area;
    stream.ReadBounds(*area.AsRect());
    int charSpacing;
    const wchar_t* text = CHelpHistoryScript::ReadText(stream, charSpacing);
    uint fontId = stream.ReadResourceId();
    return ScriptValue(new CStaticText(area, text, charSpacing, stream.ReadSubExpr(), fontId));
}

int CHelpScript::CreateButton(CDSScript* script) {
    CDSScript& stream = *script;
    POINT origin = stream.ReadPosition();
    const wchar_t* caption = stream.ReadPointer<const wchar_t>();
    ushort command = static_cast<ushort>(stream.ReadSubExpr());
    CButton* button =
        new CButton(CDSImage::Point(origin.x, origin.y), caption, command, false, GameSample::IconClick, 0);
    return ScriptValue(button);
}

int CHelpScript::CreateBitmapView(CDSScript* script) {
    CDSScript& stream = *script;
    POINT origin = stream.ReadPosition();
    CDSImage::RasterRef image(dsApp->resources->GetResource(stream.ReadI32(), NULL));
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

CDSObject* CHelpScript::GetOwner() {
    return this;
}

void CHelpScript::ReleaseObject() {
    ReleaseRef();
}
