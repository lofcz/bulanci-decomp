#include "CHistoryScript.h"
#include "CHelpHistoryScript.h"
#include "CDSApp.h"
#include "CDSBitmap.h"
#include "CStaticText.h"
#include "CMovieView.h"

DS_IMPLEMENT_CLASS(CHistoryScript, CDSScript);
DS_IMPLEMENT_INTERFACE(CHistoryScript, IDSReferenced, referencedLink);
DS_IMPLEMENT_INTERFACE(CHistoryScript, IDSResource, resourceLink);

CDSScript::Opcode CHistoryScript::historyOpcodes[] = {
    &CHistoryScript::CreateLabel,
    &CHistoryScript::CreateTextBox,
    &CHistoryScript::CreateBitmapView,
    &CHelpHistoryScript::SetTextColors,
    &CHelpHistoryScript::KeepFirst,
    &CHelpHistoryScript::SetBitmapOpacity,
    &CHistoryScript::AddChild,
    &CHistoryScript::CreateMovieView
};

CHistoryScript::CHistoryScript() : pageView(NULL) {
    InstallOpcodeTable(FirstCustomOpcode, historyOpcodes, _countof(historyOpcodes));
}

int CHistoryScript::CreateLabel(CDSScript* script) {
    CDSScript& stream = *script;
    POINT origin = stream.ReadPosition();
    int charSpacing;
    const wchar_t* text = CHelpHistoryScript::ReadText(stream, charSpacing);
    return ScriptValue(new CStaticText(CDSImage::Point(origin.x, origin.y), text,
                                       charSpacing, stream.ReadResourceId()));
}

int CHistoryScript::CreateTextBox(CDSScript* script) {
    CDSScript& stream = *script;
    ViewRect area;
    stream.ReadBounds(*area.AsRect());
    int charSpacing;
    const wchar_t* text = CHelpHistoryScript::ReadText(stream, charSpacing);
    uint fontId = stream.ReadResourceId();
    return ScriptValue(new CStaticText(area, text, charSpacing, stream.ReadSubExpr(), fontId));
}

int CHistoryScript::CreateBitmapView(CDSScript* script) {
    CDSScript& stream = *script;
    POINT origin = stream.ReadPosition();
    CDSImage::RasterRef image(dsApp->resources->GetResource(stream.ReadI32(), NULL));
    return ScriptValue(new CDSBitmap(origin.x, origin.y, image));
}

int CHistoryScript::CreateMovieView(CDSScript* script) {
    CDSScript& stream = *script;
    POINT position = stream.ReadPosition();
    uint fallbackImageId = stream.ReadResourceId();
    uint posterId = stream.ReadSubExpr();
    uint movieId = stream.ReadSubExpr();
    return ScriptValue(new CMovieView(position.x, position.y, fallbackImageId, posterId, movieId));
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
