#pragma once

#include "CDSScript.h"
#include "CDSResInfo.h"
#include "GameEvent.h"
#include "IDSUpdated.h"

class CBulanek;
class CDSRect;
class CDynPtrArray;
class CGame;
class CGaming;

class CLevelScript : public CDSScript, public IDSReferenced, public IDSResource, public IDSUpdated {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink resourceLink;
    static CDSInterfaceLink updatedLink;

    CGaming* gaming;
    CGame* game;

    enum LevelGlobal { LevelName, LevelVersion, LevelGuid };

    CBulanek* FindPlayer(uchar slot);
    void ReadShot(POINT& position, uchar& direction, uchar& slot, uchar& flags);
    void SpawnShot(const POINT& position, uchar direction, uchar slot, uchar flags,
                   const CDSCollection* frames = NULL);

    static CLevelScript* AsLevel(CDSScript* script) { return static_cast<CLevelScript*>(script); }

public:
    DS_DECLARE_CLASS(CLevelScript);
    enum { LevelOpcodeCount = 58 };
    CLevelScript();
    virtual CDSObject* GetOwner();
    virtual void OnTimer(uint index);
    virtual void ReleaseObject();

    void Describe(int language) { CallExport(LevelEvent::Describe, 1, &language); }
    const wchar_t* GetLevelName() { return reinterpret_cast<const wchar_t*>(GetGlobalVar(LevelName)); }
    int GetLevelVersion() { return GetGlobalVar(LevelVersion); }
    const wchar_t* GetLevelGuid() { return reinterpret_cast<const wchar_t*>(GetGlobalVar(LevelGuid)); }

    void Bind(CGaming* gaming, CGame* game);
    void QueueActiveTimers(CDynPtrArray* queue);
    static uint ReadZone(CDSRect* area, CDSScript* script);

private:
    static Opcode levelOpcodes[];

    static int OpCreateAnim(CDSScript* script);
    static int OpCreateImage(CDSScript* script);
    static int OpCreateObstacle(CDSScript* script);
    static int OpSetObstacleBounds(CDSScript* script);
    static int OpSetOrderAxis(CDSScript* script);
    static int OpInsertBulanci(CDSScript* script);
    static int OpInsertView(CDSScript* script);
    static int OpSetInsertMode(CDSScript* script);
    static int OpLoadPreface(CDSScript* script);
    static int OpSetMusic(CDSScript* script);
    static int OpSetActive(CDSScript* script);
    static int OpBindToSlot(CDSScript* script);
    static int OpResortDepth(CDSScript* script);
    static int OpSetPosition(CDSScript* script);
    static int OpShowView(CDSScript* script);
    static int OpHideView(CDSScript* script);
    static int OpEvaluateAndReturnFirst(CDSScript* script);
    static int OpGetSlot(CDSScript* script);
    static int OpSetAnim(CDSScript* script);
    static int OpPauseAnim(CDSScript* script);
    static int OpPlaySlotSound(CDSScript* script);
    static int OpSetAnimStopFrame(CDSScript* script);
    static int OpFireShot(CDSScript* script);
    static int OpRegisterTimer(CDSScript* script);
    static int OpResumeTimer(CDSScript* script);
    static int OpSuspendTimer(CDSScript* script);
    static int OpReleaseTimer(CDSScript* script);
    static int OpSetTimerDelay(CDSScript* script);
    static int OpDefineSimpleTraceArea(CDSScript* script);
    static int OpIsServer(CDSScript* script);
    static int OpStrmSend(CDSScript* script);
    static int OpSetCommStrm(CDSScript* script);
    static int OpIsNet(CDSScript* script);
    static int OpSetOpacity(CDSScript* script);
    static int OpSetImageMask(CDSScript* script);
    static int OpPlayAnim(CDSScript* script);
    static int OpSetTimerData(CDSScript* script);
    static int OpGetTimerData(CDSScript* script);
    static int OpDefineTraceArea(CDSScript* script);
    static int OpTeleportPlayer(CDSScript* script);
    static int OpTeleportPlayerTo(CDSScript* script);
    static int OpRemoveView(CDSScript* script);
    static int OpIsAnimationPlaying(CDSScript* script);
    static int OpSeekAnim(CDSScript* script);
    static int OpNewCollection(CDSScript* script);
    static int OpCollectionCount(CDSScript* script);
    static int OpCollectionResize(CDSScript* script);
    static int OpCollectionGet(CDSScript* script);
    static int OpCollectionSet(CDSScript* script);
    static int OpCollectionRemove(CDSScript* script);
    static int OpCollectionInsert(CDSScript* script);
    static int OpFreeObject(CDSScript* script);
    static int OpGetResource(CDSScript* script);
    static int OpFireShotEx(CDSScript* script);
    static int OpEnableFireThrough(CDSScript* script);
    static int OpInsertVampires(CDSScript* script);
    static int OpInsertOpponent(CDSScript* script);
    static int OpCreateMine(CDSScript* script);
};

C_ASSERT(sizeof(CLevelScript) == 0x460);
