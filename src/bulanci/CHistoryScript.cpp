#include "CHistoryScript.h"
#include "CHelpHistoryScript.h"
#include "CDSApp.h"
#include "CDSBitmap.h"
#include "CStaticText.h"
#include "CMovieView.h"

// !FUNC 0x0047bfc0 BEGIN
ClassRegEntry historyScriptClass(CHistoryScript::ClassId, &scriptClass, CHistoryScript::CreateObject);
// !FUNC 0x0047bfc0 END

// !FUNC 0x0047e3a0 BEGIN
// !FUNC 0x0047e3a0 END

// !FUNC 0x0047bff0 BEGIN
CDSInterfaceLink historyScriptReferenced(&historyScriptClass, &referencedInterface,
    CastClassInterface<CHistoryScript, IDSReferenced>);
// !FUNC 0x0047bff0 END

// !FUNC 0x0047e3b0 BEGIN
// !FUNC 0x0047e3b0 END

// !FUNC 0x0047c020 BEGIN
CDSInterfaceLink historyScriptResource(&historyScriptClass, &resourceInterface,
    CastClassInterface<CHistoryScript, IDSResource>);
// !FUNC 0x0047c020 END

// !FUNC 0x0047e3c0 BEGIN
// !FUNC 0x0047e3c0 END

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

// !FUNC 0x004226c0 BEGIN
CHistoryScript::CHistoryScript() : pageView(0) {
    CDSScript_InstallOpcodeTable(FirstCustomOpcode, historyOpcodes,
                                 sizeof(historyOpcodes) / sizeof(*historyOpcodes));
}
// !FUNC 0x004226c0 END

// !FUNC 0x00422760 BEGIN
ClassRegEntry* CHistoryScript::GetObjectClassTable() {
    return &historyScriptClass;
}
// !FUNC 0x00422760 END

// !FUNC 0x00422780 BEGIN
// !FUNC 0x00422780 END

// !FUNC 0x00422790 BEGIN
// !FUNC 0x00422790 END

// !FUNC 0x004227a0 BEGIN
// !FUNC 0x004227a0 END

// !FUNC 0x004227b0 BEGIN
// !FUNC 0x004227b0 END

// !FUNC 0x004229b0 BEGIN
void* __cdecl CHistoryScript::CreateObject() {
    return new CHistoryScript;
}
// !FUNC 0x004229b0 END

// !FUNC 0x00422ae0 BEGIN
// !FUNC 0x00422ae0 END

// !FUNC 0x00422b00 BEGIN
int CHistoryScript::HhBuildStaticTextAuto(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    const wchar_t* text = reinterpret_cast<const wchar_t*>(stream.ReadSubExpr());
    uint charSpacing = stream.ReadSubExpr();
    CStaticText* widget = new CStaticText(CDSImage::Point(x, y), text, charSpacing, stream.ReadI32());
    return reinterpret_cast<int>(widget);
}
// !FUNC 0x00422b00 END

// !FUNC 0x00422bc0 BEGIN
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
// !FUNC 0x00422bc0 END

// !FUNC 0x00423530 BEGIN
int CHistoryScript::HhBuildHistoryBitmapWidget(CDSScript* script) {
    CDSScript& stream = *script;
    CDSImage::Point origin;
    origin.x = stream.ReadSubExpr();
    origin.y = stream.ReadSubExpr();
    CDSImage::RasterRef image(dsApp->resources->GetResource(stream.ReadI32(), 0));
    return reinterpret_cast<int>(new CDSBitmap(origin.x, origin.y, image));
}
// !FUNC 0x00423530 END

// !FUNC 0x00423820 BEGIN
int CHistoryScript::HBuildHistoryMovieWidget(CDSScript* script) {
    CDSScript& stream = *script;
    int x = stream.ReadSubExpr();
    int y = stream.ReadSubExpr();
    uint fallbackImageId = stream.ReadI32();
    uint posterId = stream.ReadSubExpr();
    uint movieId = stream.ReadSubExpr();
    return reinterpret_cast<int>(new CMovieView(x, y, fallbackImageId, posterId, movieId));
}
// !FUNC 0x00423820 END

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
