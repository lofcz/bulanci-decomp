#pragma once

#include "CDSScript.h"
#include "CDSResInfo.h"
#include "CDSUpdatedItem.h"

class CDSRect;
class CDynPtrArray;

class CLevelScript : public CDSScript, public IDSReferenced, public IDSResource, public IDSUpdated {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink resourceLink;
    static CDSInterfaceLink updatedLink;

    CGaming* gaming;
    CGame* game;

    CBulanek* FindPlayer(uchar slot);
    void ReadShot(POINT& position, uchar& direction, uchar& slot, uchar& flags);
    void SpawnShot(const POINT& position, uchar direction, uchar slot, uchar flags, const CDSCollection* frames = NULL);

    static CLevelScript* AsLevel(CDSScript* script) {
        return static_cast<CLevelScript*>(script);
    }

public:
    enum { ClassId = 0x7ea, LevelOpcodeCount = 58 };
    static ClassRegEntry classInfo;
    CLevelScript();
    static void* __cdecl CreateObject();
    virtual CDSObject* GetOwner();
    virtual void OnTimer(uint index);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();

    void Bind(CGaming* gaming, CGame* game);
    void QueueActiveTimers(CDynPtrArray* queue);
    static uint ReadZone(CDSRect* area, CDSScript* script);

    static int OpCreateAnim(CDSScript* script);
    static int OpCreateBitmap(CDSScript* script);
    static int OpCreateObstacle(CDSScript* script);
    static int OpSetObstacleBounds(CDSScript* script);
    static int OpSetDepthOffset(CDSScript* script);
    static int OpInsertPlayers(CDSScript* script);
    static int OpInsertView(CDSScript* script);
    static int OpSetInsertMode(CDSScript* script);
    static int OpLoadPreface(CDSScript* script);
    static int OpSetMusic(CDSScript* script);
    static int OpSetActive(CDSScript* script);
    static int OpBindToSlot(CDSScript* script);
    static int OpResortDepth(CDSScript* script);
    static int OpTranslateTo(CDSScript* script);
    static int OpShowView(CDSScript* script);
    static int OpHideView(CDSScript* script);
    static int OpEvalSeq3(CDSScript* script);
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
    static int OpDefineDangerZone(CDSScript* script);
    static int OpIsServer(CDSScript* script);
    static int OpStrmSend(CDSScript* script);
    static int OpSetCommStream(CDSScript* script);
    static int OpNetworkMode(CDSScript* script);
    static int OpSetOpacity(CDSScript* script);
    static int OpSetViewImage(CDSScript* script);
    static int OpPlayAnim(CDSScript* script);
    static int OpSetTimerData(CDSScript* script);
    static int OpGetTimerData(CDSScript* script);
    static int OpDefineTraceArea(CDSScript* script);
    static int OpKillObject(CDSScript* script);
    static int OpTeleportPlayerTo(CDSScript* script);
    static int OpRemoveView(CDSScript* script);
    static int OpIsAnimationPlaying(CDSScript* script);
    static int OpSeekAnim(CDSScript* script);
    static int OpNewCollection(CDSScript* script);
    static int OpCollectionCount(CDSScript* script);
    static int OpCollectionResize(CDSScript* script);
    static int OpCollectionGet(CDSScript* script);
    static int OpArraySet(CDSScript* script);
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

STATIC_ASSERT(sizeof(CLevelScript) == 0x460);
