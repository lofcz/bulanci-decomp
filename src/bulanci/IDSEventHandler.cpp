#include "CDSView.h"
#include "CDSQueue.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047c7d0 BEGIN
CDSClassRegistry eventHandlerInterface(4);
// !FUNC 0x0047c7d0 END

// !FUNC 0x0047e670 BEGIN
// VC8 generates the exit callback for eventHandlerInterface.
// !FUNC 0x0047e670 END

// !FUNC 0x00402880 BEGIN
/* 402880-402886 00006 */
CDSClassRegistry* IDSEventHandler::GetInterfaceTypeInfo() {
    return &eventHandlerInterface;
}
// !FUNC 0x00402880 END

// !FUNC 0x0042ec40 BEGIN
/* 42EC40-42EC8C 0004C */
bool IDSEventHandler::SendEvent(ushort category, ushort message, uint first, uint second) {
    if (!(eventMask & category))
        return false;
    CDSEventRecord event;
    event.category = category;
    event.message = message;
    event.first = first;
    event.second = second;
    event.target = this;
    CDSView_DispatchEvent(&event);
    return true;
}
// !FUNC 0x0042ec40 END

// !FUNC 0x0042ec90 BEGIN
/* 42EC90-42ECB2 00022 */
bool IDSEventHandler::DispatchEvent(CDSEventRecord* event) {
    if (!(eventMask & event->category))
        return false;
    event->target = this;
    CDSView_DispatchEvent(event);
    return true;
}
// !FUNC 0x0042ec90 END

// !FUNC 0x0042ecc0 BEGIN
/* 42ECC0-42ECE5 00025 */
bool IDSEventHandler::SendEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second) {
    return target ? target->SendEvent(category, message, first, second) : false;
}
// !FUNC 0x0042ecc0 END

// !FUNC 0x0042f590 BEGIN
/* 42F590-42F5B5 00025 */
bool IDSEventHandler::PostEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second) {
    return target ? target->PostEvent(category, message, first, second) : false;
}
// !FUNC 0x0042f590 END

// !FUNC 0x0042f390 BEGIN
/* 42F390-42F3DD 0004D */
bool IDSEventHandler::PostEvent(ushort category, ushort message, uint first, uint second) {
    if (!(eventMask & category))
        return false;
    CDSEventRecord event;
    event.category = category;
    event.message = message;
    event.first = first;
    // Q14: Set the queue destination before the final payload word.
    event.target = this;
    event.second = second;
    return DAT_004b7bf0->CDSQueue_Push(&event);
}
// !FUNC 0x0042f390 END

// !FUNC 0x0042f3e0 BEGIN
/* 42F3E0-42F404 00024 */
bool IDSEventHandler::PostEvent(CDSEventRecord* event) {
    if (!(eventMask & event->category))
        return false;
    event->target = this;
    return DAT_004b7bf0->CDSQueue_Push(event);
}
// !FUNC 0x0042f3e0 END
