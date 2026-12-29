#include "CHistoryScript.h"
#include "CHelpHistoryScript.h"
#include "CDSApp.h"
#include "CDSBitmap.h"
#include "CStaticText.h"
#include "CMovieView.h"

ClassRegEntry CHistoryScript::classInfo(ClassId, &CDSScript::classInfo, CreateObject);

CDSInterfaceLink historyScriptReferenced(&CHistoryScript::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CHistoryScript, IDSReferenced>);

CDSInterfaceLink historyScriptResource(&CHistoryScript::classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CHistoryScript, IDSResource>);

extern "C" {
CDSScript::Opcode historyOpcodes[] = {
    &CHistoryScript::CreateLabel,
    &CHistoryScript::CreateTextBox,
    &CHistoryScript::CreateBitmapView,
    &CHelpHistoryScript::SetTextColors,
    &CHelpHistoryScript::KeepFirst,
    &CHelpHistoryScript::SetBitmapOpacity,
    &CHistoryScript::AddChild,
    &CHistoryScript::CreateMovieView
};
}

CHistoryScript::CHistoryScript() : pageView(0) {
    InstallOpcodeTable(FirstCustomOpcode, historyOpcodes,
                                 sizeof(historyOpcodes) / sizeof(*historyOpcodes));
}

ClassRegEntry* CHistoryScript::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CHistoryScript::CreateObject() {
    return new CHistoryScript;
}

int CHistoryScript::CreateLabel(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    const wchar_t* text = stream.ReadPointer<const wchar_t>();
    uint charSpacing = stream.ReadSubExpr();
    CStaticText* widget = new CStaticText(CDSImage::Point(x, y), text, charSpacing, stream.ReadI32());
    return ScriptValue(widget);
}

int CHistoryScript::CreateTextBox(CDSScript* script) {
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

int CHistoryScript::CreateBitmapView(CDSScript* script) {
    CDSScript& stream = *script;
    CDSImage::Point origin;
    origin.x = stream.ReadSubExpr();
    origin.y = stream.ReadSubExpr();
    CDSImage::RasterRef image(dsApp->resources->GetResource(stream.ReadI32(), 0));
    return ScriptValue(new CDSBitmap(origin.x, origin.y, image));
}

int CHistoryScript::CreateMovieView(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    uint fallbackImageId = stream.ReadI32();
    uint posterId = stream.ReadSubExpr();
    uint movieId = stream.ReadSubExpr();
    return ScriptValue(new CMovieView(x, y, fallbackImageId, posterId, movieId));
}

int CHistoryScript::AddChild(CDSScript* script) {
    CHistoryScript* history = static_cast<CHistoryScript*>(script);
    CDSView* child = history->ReadPointer<CDSView>();
    history->pageView->AddChild(child);
    return ScriptValue(child);
}

void CHistoryScript::SetPageView(CDSView* parent) {
    pageView = parent;
}

CDSObject* CHistoryScript::GetOwner() {
    return this;
}

void CHistoryScript::ReleaseObject() {
    ReleaseRef();
}
