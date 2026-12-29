#include "CDSChain.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSSimpleException.h"
#include "IDSStreamable.h"
#include "IDSStream.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
extern "C" void __cdecl qsort(void* data, size_t count, size_t size,
                             int (__cdecl *compare)(const void*, const void*));
STATIC_ASSERT(sizeof(CDSChain) == 0x14);
// !PROLOGUE END

// !FUNC 0x0047c910 BEGIN
ClassRegEntry chainClass(0x4f, &DAT_004b7bfc, CDSChain::CreateObject);
// !FUNC 0x0047c910 END

// !FUNC 0x0047e710 BEGIN
// VC8 generates the exit callback for chainClass.
// !FUNC 0x0047e710 END

// !FUNC 0x0047c940 BEGIN
CDSInterfaceLink chainStreamable(&chainClass, &DAT_004b7cd8,
    CastClassInterface<CDSChain, IDSStreamable>);
// !FUNC 0x0047c940 END

// !FUNC 0x0047e720 BEGIN
// VC8 generates the exit callback for chainStreamable.
// !FUNC 0x0047e720 END

// !FUNC 0x0042fa80 BEGIN
/* 42FA80-42FAAA 0002A */
void* CDSChain::CreateObject() {
    return new CDSChain;
}
// !FUNC 0x0042fa80 END

// !FUNC 0x004011f0 BEGIN
/* 4011F0-4011F6 00006 */
uchar* IDSStreamable::GetInterfaceTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7cd8);
}
// !FUNC 0x004011f0 END

// !FUNC 0x00401200 BEGIN
/* 401200-401206 00006 */
char** CDSChain::GetObjectClassTable() {
    return reinterpret_cast<char**>(&chainClass);
}
// !FUNC 0x00401200 END

// !FUNC 0x00401210 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00401210 END

// !FUNC 0x00401260 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00401260 END

// !FUNC 0x0041aa40 BEGIN
// Generated from the virtual ReleaseObject override.
// !FUNC 0x0041aa40 END

// !FUNC 0x0042ac90 BEGIN
/* 42AC90-42AC94 00004 */
CDSObject* CDSChain::GetOwner() {
    return this;
}
// !FUNC 0x0042ac90 END

// !FUNC 0x0042fb70 BEGIN
/* 42FB70-42FC2F 000BF */
void CDSChain::Deserialize(IDSStream* stream) {
    ClearChildren(true);
    uint remaining;
    stream->ReadBytes(&remaining, sizeof(remaining));
    try {
        while (remaining--) {
            uint id;
            stream->ReadBytes(&id, sizeof(id));
            CDSChained* child = static_cast<CDSChained*>(ClassRegEntry::InitializeByClassId(id));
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
/* 42FC30-42FC97 00067 */
void CDSChain::Serialize(IDSStream* stream) {
    stream->WriteBytes(&count, sizeof(count));
    for (CDSChained* child = GetFirst(); child; child = GetNext(child)) {
        int id = reinterpret_cast<ClassRegEntry*>(child->GetObjectClassTable())->id;
        stream->WriteBytes(&id, sizeof(id));
        child->Serialize(stream);
    }
}
// !FUNC 0x0042fc30 END

// !FUNC 0x0042fcd0 BEGIN
/* 42FCD0-42FD2B 0005B */
CDSChain::~CDSChain() {
    ClearChildren(true);
}
// !FUNC 0x0042fcd0 END

// !FUNC 0x0042f780 BEGIN
/* 42F780-42F79B 0001B */
void CDSChained::Link(CDSChained*& leftNext, CDSChained*& rightPrevious) {
    next = leftNext;
    previous = rightPrevious;
    leftNext = this;
    rightPrevious = this;
}
// !FUNC 0x0042f780 END

// !FUNC 0x0042f7a0 BEGIN
/* 42F7A0-42F7BB 0001B */
void CDSChained::Unlink() {
    previous->next = next;
    next->previous = previous;
    previous = 0;
    next = 0;
}
// !FUNC 0x0042f7a0 END

// !FUNC 0x0042f820 BEGIN
/* 42F820-42F844 00024 */
void CDSChained::InsertAfter(CDSChained* anchor) {
    if (!anchor) {
        previous = this;
        next = this;
    } else {
        Link(anchor->next, anchor->next->previous);
    }
}
// !FUNC 0x0042f820 END

// !FUNC 0x0042f850 BEGIN
/* 42F850-42F873 00023 */
void CDSChained::InsertBefore(CDSChained* anchor) {
    if (!anchor) {
        previous = this;
        next = this;
    } else {
        Link(anchor->previous->next, anchor->previous);
    }
}
// !FUNC 0x0042f850 END

// !FUNC 0x0042f880 BEGIN
/* 42F880-42F88A 0000A */
void CDSChained::MoveAfter(CDSChained* anchor) {
    Unlink();
    InsertAfter(anchor);
}
// !FUNC 0x0042f880 END

// !FUNC 0x0042f890 BEGIN
/* 42F890-42F89A 0000A */
void CDSChained::MoveBefore(CDSChained* anchor) {
    Unlink();
    InsertBefore(anchor);
}
// !FUNC 0x0042f890 END

// !FUNC 0x0042f7c0 BEGIN
/* 42F7C0-42F7CC 0000C */
CDSChained* CDSChain::GetFirst() {
    if (!last)
        return 0;
    return last->next;
}
// !FUNC 0x0042f7c0 END

// !FUNC 0x0042f7d0 BEGIN
/* 42F7D0-42F7D4 00004 */
CDSChained* CDSChain::GetLast() {
    return last;
}
// !FUNC 0x0042f7d0 END

// !FUNC 0x0042f7e0 BEGIN
/* 42F7E0-42F7F5 00015 */
CDSChained* CDSChain::GetPrevious(CDSChained* current) {
    CDSChained* previous = current->previous;
    return last != previous ? previous : 0;
}
// !FUNC 0x0042f7e0 END

// !FUNC 0x0042f800 BEGIN
/* 42F800-42F813 00013 */
void CDSChain::ReleaseIndex() {
    if (index)
        DAT_004b7c94.Free(index);
}
// !FUNC 0x0042f800 END

// !FUNC 0x0042f8b0 BEGIN
/* 42F8B0-42F91D 0006D */
CDSChained* CDSChain::CDSChain_GetChildAtIndex(int position) {
    if (position < 0 || position > count)
        CDSSimpleException::CDSSimpleException_Throw(0x17, 0x1a);
    if (index)
        return index[position];
    CDSChained* child;
    if (position < (count >> 1)) {
        child = GetFirst();
        while (position--)
            child = child->next;
    } else {
        child = GetLast();
        while (++position < count)
            child = child->previous;
    }
    return child;
}
// !FUNC 0x0042f8b0 END

// !FUNC 0x0042f920 BEGIN
/* 42F920-42F937 00017 */
CDSChained* CDSChain::GetNext(CDSChained* current) {
    CDSChained* next = current->next;
    return GetFirst() != next ? next : 0;
}
// !FUNC 0x0042f920 END

// !FUNC 0x0042f940 BEGIN
/* 42F940-42F980 00040 */
void CDSChain::RemoveListNode(CDSChained* node, bool release) {
    ReleaseIndex();
    if (node == last) {
        if (node->next == node)
            last = 0;
        else
            last = node->previous;
    }
    node->Unlink();
    --count;
    if (release)
        node->ReleaseObject();
}
// !FUNC 0x0042f940 END

// !FUNC 0x0042f980 BEGIN
/* 42F980-42F9A6 00026 */
void CDSChain::Prepend(CDSChained* node) {
    ReleaseIndex();
    ++count;
    node->InsertAfter(last);
    if (!last)
        last = node;
}
// !FUNC 0x0042f980 END

// !FUNC 0x0042f9b0 BEGIN
/* 42F9B0-42F9D0 00020 */
void CDSChain::Append(CDSChained* node) {
    ReleaseIndex();
    ++count;
    node->InsertAfter(last);
    last = node;
}
// !FUNC 0x0042f9b0 END

// !FUNC 0x0042f9d0 BEGIN
/* 42F9D0-42FA1D 0004D */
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
/* 42FA20-42FA44 00024 */
void CDSChain::MoveAfter(CDSChained* node, CDSChained* anchor) {
    ReleaseIndex();
    node->MoveAfter(anchor);
    if (anchor == last)
        last = node;
}
// !FUNC 0x0042fa20 END

// !FUNC 0x0042fa50 BEGIN
/* 42FA50-42FA75 00025 */
void CDSChain::MoveBefore(CDSChained* node, CDSChained* anchor) {
    ReleaseIndex();
    if (node == last)
        last = node->previous;
    node->MoveBefore(anchor);
}
// !FUNC 0x0042fa50 END

// !FUNC 0x0042fab0 BEGIN
/* 42FAB0-42FAD7 00027 */
void CDSChain::ClearChildren(bool release) {
    while (count != 0)
        RemoveListNode(last, release);
}
// !FUNC 0x0042fab0 END

// !FUNC 0x0042fae0 BEGIN
/* 42FAE0-42FB67 00087 */
void CDSChain::Sort(int (__cdecl *compare)(const void*, const void*)) {
    if (count > 1) {
        CDSChained** nodes = static_cast<CDSChained**>(
            DAT_004b7c94.Allocate(count * sizeof(CDSChained*)));
        CDSChained* node = GetFirst();
        int length = 0;
        for (; node; node = GetNext(node))
            nodes[length++] = node;
        qsort(nodes, count, sizeof(CDSChained*), compare);
        ClearChildren(false);
        while (length)
            Prepend(nodes[--length]);
        DAT_004b7c94.Free(nodes);
    }
}
// !FUNC 0x0042fae0 END

