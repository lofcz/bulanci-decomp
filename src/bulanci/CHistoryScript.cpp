#include "CHistoryScript.h"
#include "CHelpHistoryScript.h"
#include "CDSApp.h"
#include "CDSBitmap.h"
#include "CStaticText.h"
#include "CMovieView.h"

ClassRegEntry historyScriptClass(CHistoryScript::ClassId, &scriptClass, CHistoryScript::CreateObject);

CDSInterfaceLink historyScriptReferenced(&historyScriptClass, &referencedInterface,
    CastClassInterface<CHistoryScript, IDSReferenced>);

CDSInterfaceLink historyScriptResource(&historyScriptClass, &resourceInterface,
    CastClassInterface<CHistoryScript, IDSResource>);

extern "C" {
CDSScript::Opcode historyOpcodes[] = {
    &CHistoryScript::HhBuildStaticTextAuto,
    &CHistoryScript::HhBuildStaticTextSized,
    &CHistoryScript::HhBuildHistoryBitmapWidget,
    &CHelpHistoryScript::HhSetStaticTextStyleAttrs,
    &CHelpHistoryScript::HhPassFirstSubExpr,
    &CHelpHistoryScript::HhSetByteFieldAt0x18,
    &CHistoryScript::HhAddChildToParentView,
    &CHistoryScript::HBuildHistoryMovieWidget
};
}

CHistoryScript::CHistoryScript() : pageView(0) {
    CDSScript_InstallOpcodeTable(FirstCustomOpcode, historyOpcodes,
                                 sizeof(historyOpcodes) / sizeof(*historyOpcodes));
}

ClassRegEntry* CHistoryScript::GetObjectClassTable() {
    return &historyScriptClass;
}

void* __cdecl CHistoryScript::CreateObject() {
    return new CHistoryScript;
}

int CHistoryScript::HhBuildStaticTextAuto(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    const wchar_t* text = reinterpret_cast<const wchar_t*>(stream.ReadSubExpr());
    uint charSpacing = stream.ReadSubExpr();
    CStaticText* widget = new CStaticText(CDSImage::Point(x, y), text, charSpacing, stream.ReadI32());
    return reinterpret_cast<int>(widget);
}

int CHistoryScript::HhBuildStaticTextSized(CDSScript* script) {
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

int CHistoryScript::HhBuildHistoryBitmapWidget(CDSScript* script) {
    CDSScript& stream = *script;
    CDSImage::Point origin;
    origin.x = stream.ReadSubExpr();
    origin.y = stream.ReadSubExpr();
    CDSImage::RasterRef image(dsApp->resources->GetResource(stream.ReadI32(), 0));
    return reinterpret_cast<int>(new CDSBitmap(origin.x, origin.y, image));
}

int CHistoryScript::HBuildHistoryMovieWidget(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    uint fallbackImageId = stream.ReadI32();
    uint posterId = stream.ReadSubExpr();
    uint movieId = stream.ReadSubExpr();
    return reinterpret_cast<int>(new CMovieView(x, y, fallbackImageId, posterId, movieId));
}

int CHistoryScript::HhAddChildToParentView(CDSScript* script) {
    CHistoryScript* history = static_cast<CHistoryScript*>(script);
    CDSView* child = reinterpret_cast<CDSView*>(history->ReadSubExpr());
    history->pageView->CDSView_AddChild(child, 0);
    return reinterpret_cast<int>(child);
}

void CHistoryScript::SetBoundParentView(CDSView* parent) {
    pageView = parent;
}

CDSObject* CHistoryScript::GetOwner() {
    return this;
}

void CHistoryScript::ReleaseObject() {
    ReleaseRef();
}
