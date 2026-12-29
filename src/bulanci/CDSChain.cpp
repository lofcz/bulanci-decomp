#include "CDSChain.h"
#include "CDSAllocator.h"
#include "GameText.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include <stdlib.h>

ClassRegEntry CDSChain::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSChain::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSChain, IDSStreamable>);

ClassRegEntry CDSChained::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSChained::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSChained, IDSStreamable>);

void* CDSChained::CreateObject() {
    return new CDSChained;
}

ClassRegEntry* CDSChained::GetObjectClassTable() {
    return &classInfo;
}

CDSChained::~CDSChained() {}

void CDSChained::Link(CDSChained*& leftNext, CDSChained*& rightPrevious) {
    next = leftNext;
    previous = rightPrevious;
    leftNext = this;
    rightPrevious = this;
}

void CDSChained::Unlink() {
    previous->next = next;
    next->previous = previous;
    previous = 0;
    next = 0;
}

void CDSChained::InsertAfter(CDSChained* anchor) {
    if (!anchor) {
        next = previous = this;
    } else {
        Link(anchor->next, anchor->next->previous);
    }
}

void CDSChained::InsertBefore(CDSChained* anchor) {
    if (!anchor) {
        next = previous = this;
    } else {
        Link(anchor->previous->next, anchor->previous);
    }
}

void CDSChained::MoveAfter(CDSChained* anchor) {
    Unlink();
    InsertAfter(anchor);
}

void CDSChained::MoveBefore(CDSChained* anchor) {
    Unlink();
    InsertBefore(anchor);
}

void* CDSChain::CreateObject() {
    return new CDSChain;
}

ClassRegEntry* CDSChain::GetObjectClassTable() {
    return &classInfo;
}

CDSObject* CDSChain::GetOwner() {
    return this;
}

CDSChain::~CDSChain() {
    ClearChildren();
}

void CDSChain::Deserialize(IDSStream* stream) {
    ClearChildren();
    int remaining;
    stream->ReadBytes(&remaining, sizeof(remaining));
    try {
        while (remaining--) {
            uint classId;
            stream->ReadBytes(&classId, sizeof(classId));
            CDSChained* node = static_cast<CDSChained*>(ClassRegEntry::InitializeByClassId(classId));
            node->Deserialize(stream);
            Append(node);
        }
    } catch (CDSException*) {
        ClearChildren();
        throw;
    }
}

void CDSChain::Serialize(IDSStream* stream) {
    stream->WriteBytes(&count, sizeof(count));
    for (CDSChained* node = GetFirst(); node; node = GetNext(node)) {
        uint classId = node->GetObjectClassTable()->id;
        stream->WriteBytes(&classId, sizeof(classId));
        node->Serialize(stream);
    }
}

CDSChained* CDSChain::GetFirst() {
    if (!tail)
        return 0;
    return tail->NextLink();
}

CDSChained* CDSChain::GetLast() {
    return tail;
}

CDSChained* CDSChain::GetPrevious(CDSChained* current) {
    CDSChained* previous = current->PreviousLink();
    return tail != previous ? previous : 0;
}

CDSChained* CDSChain::GetNext(CDSChained* current) {
    CDSChained* next = current->NextLink();
    return GetFirst() != next ? next : 0;
}

CDSChained* CDSChain::GetChild(int position) {
    if (position < 0 || position > count)
        CDSSimpleException::Throw(
            CDSSimpleException::InvalidIndex, GameText::InvalidIndex);
    if (childIndex)
        return childIndex[position];
    CDSChained* child;
    if (position < (count >> 1)) {
        child = GetFirst();
        while (position--)
            child = child->NextLink();
    } else {
        child = GetLast();
        while (++position < count)
            child = child->PreviousLink();
    }
    return child;
}

void CDSChain::ReleaseIndex() {
    if (childIndex)
        dsAllocator.Free(childIndex);
}

void CDSChain::RemoveListNode(CDSChained* node, bool release) {
    ReleaseIndex();
    if (node == tail) {
        if (node->NextLink() == node)
            tail = 0;
        else
            tail = node->PreviousLink();
    }
    node->Unlink();
    --count;
    if (release)
        node->ReleaseObject();
}

void CDSChain::Prepend(CDSChained* node) {
    ReleaseIndex();
    ++count;
    node->InsertAfter(tail);
    if (!tail)
        tail = node;
}

void CDSChain::Append(CDSChained* node) {
    ReleaseIndex();
    ++count;
    node->InsertAfter(tail);
    tail = node;
}

void CDSChain::InsertBefore(CDSChained* node, CDSChained* anchor) {
    if (!anchor) {
        Append(node);
    } else if (anchor == GetFirst()) {
        Prepend(node);
    } else {
        ReleaseIndex();
        ++count;
        node->InsertBefore(anchor);
    }
}

void CDSChain::MoveAfter(CDSChained* node, CDSChained* anchor) {
    ReleaseIndex();
    node->MoveAfter(anchor);
    if (anchor == tail)
        tail = node;
}

void CDSChain::MoveBefore(CDSChained* node, CDSChained* anchor) {
    ReleaseIndex();
    if (node == tail)
        tail = node->PreviousLink();
    node->MoveBefore(anchor);
}

void CDSChain::ClearChildren(bool release) {
    while (count)
        RemoveListNode(tail, release);
}

void CDSChain::Sort(Compare compare) {
    if (count <= 1)
        return;

    CDSChained** nodes = static_cast<CDSChained**>(dsAllocator.Allocate(count * sizeof(*nodes)));
    CDSChained* node = GetFirst();
    int length = 0;
    while (node) {
        nodes[length++] = node;
        node = GetNext(node);
    }

    qsort(nodes, count, sizeof(*nodes), compare);
    ClearChildren(false);
    while (length)
        Prepend(nodes[--length]);
    dsAllocator.Free(nodes);
}
