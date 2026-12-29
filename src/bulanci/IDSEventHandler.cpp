#include "IDSEventHandler.h"
#include "CDSQueue.h"
#include "CDSClassRegistry.h"

CDSClassRegistry IDSEventHandler::interfaceInfo(InterfaceId);

CDSClassRegistry* IDSEventHandler::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

bool IDSEventHandler::SendEvent(CDSEventRecord::Category category, ushort message, uint first, uint second) {
    if (!AcceptsEvent(category))
        return false;
    CDSEventRecord event;
    event.category = category;
    event.message = message;
    event.first = first;
    event.second = second;
    event.target = this;
    HandleEvent(&event);
    return true;
}

bool IDSEventHandler::DispatchEvent(CDSEventRecord* event) {
    if (!AcceptsEvent(event->category))
        return false;
    event->target = this;
    HandleEvent(event);
    return true;
}

bool IDSEventHandler::SendEventIfPresent(IDSEventHandler* target, CDSEventRecord::Category category,
                                          ushort message, uint first, uint second) {
    return target ? target->SendEvent(category, message, first, second) : false;
}

bool IDSEventHandler::PostEventIfPresent(IDSEventHandler* target, CDSEventRecord::Category category,
                                          ushort message, uint first, uint second) {
    return target ? target->PostEvent(category, message, first, second) : false;
}

bool IDSEventHandler::PostEvent(CDSEventRecord::Category category, ushort message, uint first, uint second) {
    if (!AcceptsEvent(category))
        return false;
    CDSEventRecord event;
    event.category = category;
    event.message = message;
    event.first = first;
    event.target = this;
    event.second = second;
    return eventQueue->Push(&event);
}

bool IDSEventHandler::PostEvent(CDSEventRecord* event) {
    if (!AcceptsEvent(event->category))
        return false;
    event->target = this;
    return eventQueue->Push(event);
}

bool IDSEventHandler::HasPendingEvent() {
    if (!eventQueue)
        return false;
    int remaining = eventQueue->GetCount();
    while (remaining) {
        CDSQueue* queue = eventQueue;
        if (queue->Peek(0)->target)
            break;
        queue->PopDiscard();
        --remaining;
    }
    return remaining > 0;
}

void IDSEventHandler::DispatchOneEvent() {
    if (eventQueue && eventQueue->GetCount()) {
        CDSEventRecord event;
        eventQueue->Pop(&event);
        if (event.target)
            event.target->HandleEvent(&event);
    }
}
