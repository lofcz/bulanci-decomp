#pragma once

class CDSAllocator;
class CDSQueue;
class CDSRect;
struct CDSClassRegistry;

extern "C" {

extern ClassRegEntry animClass;
extern ClassRegEntry bitmapClass;
extern ClassRegEntry chainedClass;
extern ClassRegEntry chatListClass;
extern ClassRegEntry directKeyboardClass;
extern ClassRegEntry directPlayClass;
extern ClassRegEntry directPlaySenderClass;
extern ClassRegEntry directSoundClass;
extern ClassRegEntry dsAppClass;
extern ClassRegEntry dsBitmapClass;
extern ClassRegEntry editClass;
extern ClassRegEntry exceptionClass;
extern ClassRegEntry gameCounterClass;
extern ClassRegEntry gameTypeDialogClass;
extern ClassRegEntry gameViewClass;
extern ClassRegEntry gamingClass;
extern ClassRegEntry gunMouseClass;
extern ClassRegEntry historyDialogClass;
extern ClassRegEntry imageMouseClass;
extern ClassRegEntry itemInfoClass;
extern ClassRegEntry levelListClass;
extern ClassRegEntry listBoxClass;
extern ClassRegEntry listViewerClass;
extern ClassRegEntry loadingLevelClass;
extern ClassRegEntry memoryQueueClass;
extern ClassRegEntry menuClass;
extern ClassRegEntry mouseClass;
extern ClassRegEntry numEditClass;
extern ClassRegEntry objectClass;
extern ClassRegEntry resourceExceptionClass;
extern ClassRegEntry resourceInfoClass;
extern ClassRegEntry resourceSignClass;
extern ClassRegEntry scriptClass;
extern ClassRegEntry scrollBarClass;
extern ClassRegEntry scrollerClass;
extern ClassRegEntry sessionListClass;
extern ClassRegEntry streamResourceInfoClass;
extern ClassRegEntry streamStorageLoadingInfoClass;
extern ClassRegEntry viewClass;
extern ClassRegEntry volumeClass;
extern ClassRegEntry wavClass;
extern ClassRegEntry windowClass;

extern CDSClassRegistry animInterfaceType;
extern CDSClassRegistry audioSourceInterface;
extern CDSClassRegistry bitmapInterface;
extern CDSClassRegistry clonableInterface;
extern CDSClassRegistry imageInterfaceType;
extern CDSClassRegistry referencedInterface;
extern CDSClassRegistry resourceInterface;
extern CDSClassRegistry runnableInterface;
extern CDSClassRegistry streamInterface;
extern CDSClassRegistry streamableInterface;
extern CDSClassRegistry updatedInterface;
extern CDSClassRegistry videoSourceInterface;

extern const char* bonusKeySequences[3];
extern const struct _GUID bulanciApplicationGuid;
extern const wchar_t* appLineBreak;
extern const wchar_t* emptyAppText;
extern const wchar_t* emptyControlText;
extern const wchar_t* windowedValueName;

extern CDSAllocator dsAllocator;
extern CDSApp* dsApp;
extern CDSCollection* updatedItems;
extern CDSPtrSlotVec registeredResources;
extern CDSQueue* eventQueue;
extern CDSRect renderClip;
extern CDSView* modalView;
extern CDSView* mouseOverView;
extern HINSTANCE appInstance;
extern HWND mainWindow;
extern int imageColorCounts[];
extern uint (__stdcall *getThreadCodePage)();
extern uint basePlayerPalette[];
extern uint defaultFontId;
extern uint defaultTextColors[4];
extern uint elapsedMilliseconds;
extern uint horizontalScrollImages[9];
extern uint imageBitsPerPixel[];
extern uint menuTabImages[6];
extern uint playerTints[];
extern uint registeredResourceCount;
extern uint startMilliseconds;
extern uint updateClientCount;
extern uint verticalScrollImages[9];
extern void* alphaBlendTable;

}
