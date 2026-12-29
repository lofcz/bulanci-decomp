#include "CDSView.h"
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
