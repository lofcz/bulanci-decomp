#pragma once

#include "CDSImage.h"
#include "IDSInterface.h"

class CDSQueue;
class IDSEventHandler;
struct CDSEventRecord {
    enum Category : ushort {
        Nothing = 0, KeyDown = 1, KeyUp = 2, Character = 4,
        MouseMove = 8, MouseDown = 0x10, MouseUp = 0x20, DoubleClick = 0x40,
        Command = 0x100, Notify = 0x200, Broadcast = 0x400,
        KeyboardEvents = KeyDown | KeyUp | Character,
        MouseEvents = MouseMove | MouseDown | MouseUp | DoubleClick,
        AllEvents = KeyboardEvents | MouseEvents | Command | Notify | Broadcast
    };
    enum CommandId {
        NoCommand = 0, CloseMask = 0x8000,
        Accept = CloseMask | 2, Cancel = CloseMask | 3, Quit = CloseMask | 4
    };
    enum Notification {
        SoundEnded = 1, FocusGained = 2, FocusLost = 3, ValidateFocus = 4,
        DefaultAction = 6, ScrollChanged = 7, AppActivated = 8, AppDeactivated = 9
    };

    IDSEventHandler* target;
    Category category;
    union {
        struct {
            ushort message;
            uint first;
            uint second;
        };
        struct {
            uchar key;
            bool systemKey;
        };
        struct {
            ushort buttons;
            IDSImage::Point mouse;
        };
    };

    void SetMessage(Category type, ushort id, uint firstValue, uint secondValue);

    static uint SenderData(const void* sender) { return reinterpret_cast<uint>(sender); }

    template<class T>
    static T* Sender(uint data) {
        return reinterpret_cast<T*>(data);
    }
};
C_ASSERT(sizeof(CDSEventRecord) == 0x14);

class __declspec(novtable) IDSEventHandler : public IDSInterface {
    static CDSQueue* eventQueue;
    static int handlerCount;

public:
    enum { InterfaceId = 4 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    IDSEventHandler();
    virtual ~IDSEventHandler();
    static bool HasPendingEvent();
    static void DispatchOneEvent();

protected:
    ushort eventMask;

public:
    int AcceptsEvent(CDSEventRecord::Category category) const { return eventMask & category; }
    void EnableEvents(ushort mask) { eventMask |= mask; }
    void ConsumeEvent(CDSEventRecord* event) {
        event->category = CDSEventRecord::Nothing;
        event->second = CDSEventRecord::SenderData(this);
    }
    virtual void HandleEvent(CDSEventRecord* event) = 0;
    bool SendEvent(CDSEventRecord::Category category, ushort message, uint first, uint second);
    bool DispatchEvent(CDSEventRecord* event);
    static bool SendEventIfPresent(IDSEventHandler* target, CDSEventRecord::Category category, ushort message,
                                   uint first, uint second);
    static bool PostEventIfPresent(IDSEventHandler* target, CDSEventRecord::Category category, ushort message,
                                   uint first, uint second);
    bool PostEvent(CDSEventRecord::Category category, ushort message, uint first, uint second);
    bool PostEvent(CDSEventRecord* event);
};

inline void CDSEventRecord::SetMessage(Category type, ushort id, uint firstValue, uint secondValue) {
    category = type;
    message = id;
    first = firstValue;
    second = secondValue;
}
