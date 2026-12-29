#include "CDSChain.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "GameText.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include <stdlib.h>
// !PROLOGUE END

// !FUNC 0x0047c910 BEGIN
ClassRegEntry chainClass(CDSChain::ClassId, &objectClass, CDSChain::CreateObject);
// !FUNC 0x0047c910 END

// !FUNC 0x0047e710 BEGIN
// !FUNC 0x0047e710 END

// !FUNC 0x0047c940 BEGIN
CDSInterfaceLink chainStreamable(&chainClass, &streamableInterface,
    CastClassInterface<CDSChain, IDSStreamable>);
// !FUNC 0x0047c940 END

// !FUNC 0x0047e720 BEGIN
// !FUNC 0x0047e720 END

// !FUNC 0x0042fa80 BEGIN
void* CDSChain::CreateObject() {
    return new CDSChain;
}
// !FUNC 0x0042fa80 END

// !FUNC 0x004011f0 BEGIN
CDSClassRegistry* IDSStreamable::GetInterfaceTypeInfo() {
    return &streamableInterface;
}
// !FUNC 0x004011f0 END

// !FUNC 0x00401200 BEGIN
ClassRegEntry* CDSChain::GetObjectClassTable() {
    return &chainClass;
}
// !FUNC 0x00401200 END

// !FUNC 0x00401210 BEGIN
// !FUNC 0x00401210 END

// !FUNC 0x00401260 BEGIN
// !FUNC 0x00401260 END

// !FUNC 0x0041aa40 BEGIN
// !FUNC 0x0041aa40 END

// !FUNC 0x0042ac90 BEGIN
CDSObject* CDSChain::GetOwner() {
    return this;
}
// !FUNC 0x0042ac90 END

// !FUNC 0x0042fb70 BEGIN
void CDSChain::Deserialize(IDSStream* stream) {
    ClearChildren(true);
    uint remaining;
    stream->ReadBytes(&remaining, sizeof(remaining));
    try {
        while (remaining--) {
            uint classId;
            stream->ReadBytes(&classId, sizeof(classId));
            CDSChained* child = static_cast<CDSChained*>(ClassRegEntry::InitializeByClassId(classId));
            child->Deserialize(stream);
            Append(child);
        }
    } catch (CDSException*) {
        ClearChildren(true);
        throw;
    }
}
// !FUNC 0x0042fb70 END

// !FUNC 0x0042fc30 BEGIN
void CDSChain::Serialize(IDSStream* stream) {
    stream->WriteBytes(&count, sizeof(count));
    for (CDSChained* child = GetFirst(); child; child = GetNext(child)) {
        int classId = child->GetObjectClassTable()->id;
        stream->WriteBytes(&classId, sizeof(classId));
        child->Serialize(stream);
    }
}
// !FUNC 0x0042fc30 END

// !FUNC 0x0042fcd0 BEGIN
CDSChain::~CDSChain() {
    ClearChildren(true);
}
// !FUNC 0x0042fcd0 END

// !FUNC 0x0042f780 BEGIN
void CDSChained::Link(CDSChained*& leftNext, CDSChained*& rightPrevious) {
    next = leftNext;
    previous = rightPrevious;
    leftNext = this;
    rightPrevious = this;
}
// !FUNC 0x0042f780 END

// !FUNC 0x0042f7a0 BEGIN
void CDSChained::Unlink() {
    previous->next = next;
    next->previous = previous;
    previous = 0;
    next = 0;
}
// !FUNC 0x0042f7a0 END

// !FUNC 0x0042f820 BEGIN
void CDSChained::InsertAfter(CDSChained* anchor) {
    if (!anchor) {
        next = previous = this;
    } else {
        Link(anchor->next, anchor->next->previous);
    }
}
// !FUNC 0x0042f820 END

// !FUNC 0x0042f850 BEGIN
void CDSChained::InsertBefore(CDSChained* anchor) {
    if (!anchor) {
        next = previous = this;
    } else {
        Link(anchor->previous->next, anchor->previous);
    }
}
// !FUNC 0x0042f850 END

// !FUNC 0x0042f880 BEGIN
void CDSChained::MoveAfter(CDSChained* anchor) {
    Unlink();
    InsertAfter(anchor);
}
// !FUNC 0x0042f880 END

// !FUNC 0x0042f890 BEGIN
void CDSChained::MoveBefore(CDSChained* anchor) {
    Unlink();
    InsertBefore(anchor);
}
// !FUNC 0x0042f890 END

// !FUNC 0x0042f7c0 BEGIN
CDSChained* CDSChain::GetFirst() {
    if (!tail)
        return 0;
    return tail->NextLink();
}
// !FUNC 0x0042f7c0 END

// !FUNC 0x0042f7d0 BEGIN
CDSChained* CDSChain::GetLast() {
    return tail;
}
// !FUNC 0x0042f7d0 END

// !FUNC 0x0042f7e0 BEGIN
CDSChained* CDSChain::GetPrevious(CDSChained* current) {
    CDSChained* previous = current->PreviousLink();
    return tail != previous ? previous : 0;
}
// !FUNC 0x0042f7e0 END

// !FUNC 0x0042f800 BEGIN
void CDSChain::ReleaseIndex() {
    if (childIndex)
        dsAllocator.Free(childIndex);
}
// !FUNC 0x0042f800 END

// !FUNC 0x0042f8b0 BEGIN
CDSChained* CDSChain::CDSChain_GetChildAtIndex(int position) {
    if (position < 0 || position > count)
        CDSSimpleException::CDSSimpleException_Throw(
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
// !FUNC 0x0042f8b0 END

// !FUNC 0x0042f920 BEGIN
CDSChained* CDSChain::GetNext(CDSChained* current) {
    CDSChained* next = current->NextLink();
    return GetFirst() != next ? next : 0;
}
// !FUNC 0x0042f920 END

// !FUNC 0x0042f940 BEGIN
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
// !FUNC 0x0042f940 END

// !FUNC 0x0042f980 BEGIN
void CDSChain::Prepend(CDSChained* node) {
    ReleaseIndex();
    ++count;
    node->InsertAfter(tail);
    if (!tail)
        tail = node;
}
// !FUNC 0x0042f980 END

// !FUNC 0x0042f9b0 BEGIN
void CDSChain::Append(CDSChained* node) {
    ReleaseIndex();
    ++count;
    node->InsertAfter(tail);
    tail = node;
}
// !FUNC 0x0042f9b0 END

// !FUNC 0x0042f9d0 BEGIN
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
// !FUNC 0x0042f9d0 END

// !FUNC 0x0042fa20 BEGIN
void CDSChain::MoveAfter(CDSChained* node, CDSChained* anchor) {
    ReleaseIndex();
    node->MoveAfter(anchor);
    if (anchor == tail)
        tail = node;
}
// !FUNC 0x0042fa20 END

// !FUNC 0x0042fa50 BEGIN
void CDSChain::MoveBefore(CDSChained* node, CDSChained* anchor) {
    ReleaseIndex();
    if (node == tail)
        tail = node->PreviousLink();
    node->MoveBefore(anchor);
}
// !FUNC 0x0042fa50 END

// !FUNC 0x0042fab0 BEGIN
void CDSChain::ClearChildren(bool release) {
    while (count)
        RemoveListNode(tail, release);
}
// !FUNC 0x0042fab0 END

// !FUNC 0x0042fae0 BEGIN
void CDSChain::Sort(Compare compare) {
    if (count <= 1)
        return;

    CDSChained** nodes = static_cast<CDSChained**>(dsAllocator.Allocate(count * sizeof(*nodes)));
    CDSChained* node = GetFirst();
    int length = 0;
    for (; node; node = GetNext(node))
        nodes[length++] = node;

    qsort(nodes, count, sizeof(*nodes), compare);
    ClearChildren(false);
    while (length)
        Prepend(nodes[--length]);
    dsAllocator.Free(nodes);
}
// !FUNC 0x0042fae0 END
