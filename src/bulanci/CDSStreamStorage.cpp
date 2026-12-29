#include "CDSStreamStorage.h"
#include "GameText.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSResourceException.h"
#include "CDSResourceSign.h"
#include "CDSStrmStgLoadingInfo.h"
#include "CDSStrmResInfo.h"
#include "CDSSimpleException.h"
#include "CDSSafeStream.h"

extern "C" __declspec(dllimport) DWORD __stdcall GetCurrentThreadId();
extern CDSClassRegistry storageInterface;
// !PROLOGUE END

// !FUNC 0x0047d010 BEGIN
ClassRegEntry streamStorageClass(CDSStreamStorage::ClassId, &objectClass,
    CDSStreamStorage::CreateObject);
// !FUNC 0x0047d010 END

// !FUNC 0x0047e970 BEGIN
// !FUNC 0x0047e970 END

// !FUNC 0x0047d040 BEGIN
CDSInterfaceLink streamStorageInterface(&streamStorageClass, &storageInterface,
    CastClassInterface<CDSStreamStorage, IDSStorage>);
// !FUNC 0x0047d040 END

// !FUNC 0x0047e980 BEGIN
// !FUNC 0x0047e980 END

// !FUNC 0x0047d070 BEGIN
CDSInterfaceLink streamStorageReferenced(&streamStorageClass, &referencedInterface,
    CastClassInterface<CDSStreamStorage, IDSReferenced>);
// !FUNC 0x0047d070 END

// !FUNC 0x0047e990 BEGIN
// !FUNC 0x0047e990 END

// !FUNC 0x00434230 BEGIN
// !FUNC 0x00434230 END

// !FUNC 0x00401850 BEGIN
ClassRegEntry* CDSStreamStorage::GetObjectClassTable() {
    return &streamStorageClass;
}
// !FUNC 0x00401850 END

// !FUNC 0x00401860 BEGIN
CDSStrmResInfo* CDSStreamStorage::GetInfo(uint key) {
    return FindResource(key);
}
// !FUNC 0x00401860 END

// !FUNC 0x00401870 BEGIN
// !FUNC 0x00401870 END

// !FUNC 0x00401890 BEGIN
// !FUNC 0x00401890 END

// !FUNC 0x004018a0 BEGIN
// !FUNC 0x004018a0 END

// !FUNC 0x004018b0 BEGIN
CDSClassRegistry* IDSStorage::GetInterfaceTypeInfo() {
    return &storageInterface;
}
// !FUNC 0x004018b0 END

// !FUNC 0x004018c0 BEGIN
void CDSStreamStorage::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x004018c0 END

// !FUNC 0x004018f0 BEGIN
// !FUNC 0x004018f0 END

// !FUNC 0x00401900 BEGIN
// !FUNC 0x00401900 END

// !FUNC 0x004339c0 BEGIN
int CDSStreamStorage::GetCount() {
    return entries.count;
}
// !FUNC 0x004339c0 END

// !FUNC 0x004339d0 BEGIN
CDSStrmResInfo* CDSStreamStorage::GetEntry(int index) {
    return EntryAt(index);
}
// !FUNC 0x004339d0 END

// !FUNC 0x00433aa0 BEGIN
// !FUNC 0x00433aa0 END

// !FUNC 0x00433cb0 BEGIN
CDSStrmResInfo* CDSStreamStorage::FindResource(uint key) {
    CDSStrmResInfo search(key);
    int index = entries.CDSCollection_FindKeyIndex(&search, CompareKey);
    if (index < 0)
        CDSResourceException::ThrowMissingResource(key);
    return EntryAt(index);
}
// !FUNC 0x00433cb0 END

// !FUNC 0x00433df0 BEGIN
CDSStreamStorage::CDSStreamStorage() {}
// !FUNC 0x00433df0 END

// !FUNC 0x00433e60 BEGIN
CDSStreamStorage::~CDSStreamStorage() {
    loaders.ClearChildren(true);
}
// !FUNC 0x00433e60 END

// !FUNC 0x00433f00 BEGIN
CDSStrmStgLoadingInfo* CDSStreamStorage::GetThreadLoader() {
    DWORD threadId = GetCurrentThreadId();
    for (CDSChained* item = loaders.GetFirst(); item; item = loaders.GetNext(item)) {
        CDSStrmStgLoadingInfo* loader = static_cast<CDSStrmStgLoadingInfo*>(item);
        if (loader->threadId == threadId)
            return loader;
    }
    CDSStrmStgLoadingInfo* loader = new CDSStrmStgLoadingInfo(threadId);
    loaders.Append(loader);
    return loader;
}
// !FUNC 0x00433f00 END

// !FUNC 0x00433f70 BEGIN
CDSObject* CDSStreamStorage::LoadEntry(CDSStrmResInfo* info, IDSStorage* storage) {
    CDSLockGuard guard(&lock);
    if (info->resource)
        return info->RetainResource();
    if (!storage)
        storage = this;
    CDSStrmStgLoadingInfo* loader = GetThreadLoader();
    longlong savedPosition;
    if (loader->depth++)
        savedPosition = source->TellPosition();
    source->Seek(info->GetStreamOffset() + dataOffset, IDSStream::SeekFromStart);
    uint classId;
    source->ReadBytes(&classId, sizeof(classId));
    if (classId != info->classId)
        CDSSimpleException::CDSSimpleException_Throw(
            CDSSimpleException::InvalidFormat, GameText::InvalidFileFormat);
    CDSObject* resource = info->LoadResource(source,
        info->GetStreamOffset() + dataOffset + sizeof(classId), info->GetStoredSize(), storage);
    if (--loader->depth)
        source->Seek(savedPosition, IDSStream::SeekFromStart);
    return resource;
}
// !FUNC 0x00433f70 END

// !FUNC 0x004340f0 BEGIN
void* CDSStreamStorage::CreateObject() {
    return new CDSStreamStorage;
}
// !FUNC 0x004340f0 END

// !FUNC 0x00434110 BEGIN
CDSObject* CDSStreamStorage::GetResource(uint key, IDSStorage* storage) {
    return LoadEntry(FindResource(key), storage);
}
// !FUNC 0x00434110 END

// !FUNC 0x00434140 BEGIN
CDSObject* CDSStreamStorage::GetResourceByIndex(int index, IDSStorage* storage) {
    void*& entry = entries.items[index];
    return LoadEntry(static_cast<CDSStrmResInfo*>(entry), storage);
}
// !FUNC 0x00434140 END

// !FUNC 0x00434250 BEGIN
void IDSResource::Detach() {
    CDSResInfo* linked = info;
    if (linked) {
        linked->resource = 0;
        linked->owner = 0;
        info = 0;
    }
}
// !FUNC 0x00434250 END

// !FUNC 0x004342f0 BEGIN
int CDSStreamStorage::CompareKey(const void* first, const void* second) {
    const CDSStrmResInfo* left = *static_cast<const CDSStrmResInfo* const*>(first);
    const CDSStrmResInfo* right = *static_cast<const CDSStrmResInfo* const*>(second);
    return static_cast<int>(left->resourceKey - right->resourceKey);
}
// !FUNC 0x004342f0 END

// !FUNC 0x00434310 BEGIN
void CDSResourceSign::Serialize(IDSStream* stream) {
    date.Write(stream);
    author.Write(stream);
    description.Write(stream);
    stream->WriteBytes(&signatureFlags, sizeof(signatureFlags));
}
// !FUNC 0x00434310 END

// !FUNC 0x00434380 BEGIN
CDSObject* CDSResInfo::RetainResource() {
    static_cast<IDSReferenced*>(resource->CheckedCast(IDSReferenced::InterfaceId))->AddRef();
    return resource;
}
// !FUNC 0x00434380 END

// !FUNC 0x004343a0 BEGIN
void CDSResourceSign::Deserialize(IDSStream* stream) {
    date.Read(stream);
    author.Read(stream);
    description.Read(stream);
    CDate flagsIntroduced;
    flagsIntroduced.SetDate(2002, 3, 13);
    if (date.Packed() >= flagsIntroduced.Packed())
        stream->ReadBytes(&signatureFlags, sizeof(signatureFlags));
}
// !FUNC 0x004343a0 END

// !FUNC 0x00434540 BEGIN
CDSResourceSign::CDSResourceSign() {}
// !FUNC 0x00434540 END

// !FUNC 0x004345c0 BEGIN
ClassRegEntry* CDSResourceSign::GetObjectClassTable() {
    return &resourceSignClass;
}
// !FUNC 0x004345c0 END

// !FUNC 0x004345d0 BEGIN
// !FUNC 0x004345d0 END

// !FUNC 0x004345e0 BEGIN
// !FUNC 0x004345e0 END

// !FUNC 0x004345f0 BEGIN
// !FUNC 0x004345f0 END

// !FUNC 0x00434600 BEGIN
// !FUNC 0x00434600 END

// !FUNC 0x00434610 BEGIN
void CDSResourceSign::ReleaseObject() {
    IDSReferenced::ReleaseRef();
}
// !FUNC 0x00434610 END

// !FUNC 0x00434640 BEGIN
// !FUNC 0x00434640 END

// !FUNC 0x00434650 BEGIN
// !FUNC 0x00434650 END

// !FUNC 0x00434660 BEGIN
// !FUNC 0x00434660 END

// !FUNC 0x00434670 BEGIN
// !FUNC 0x00434670 END

// !FUNC 0x00434760 BEGIN
CDSObject* CDSResInfo::LoadResource(IDSStream* stream, longlong offset, longlong length,
                                    IDSStorage* storage) {
    CDSObject* object = static_cast<CDSObject*>(ClassRegEntry::InitializeByClassId(classId));
    try {
        IDSResource* linkedResource = static_cast<IDSResource*>(
            object->CheckedCast(IDSResource::InterfaceId));
        IDSStreamable* streamable = static_cast<IDSStreamable*>(
            object->CheckedCast(IDSStreamable::InterfaceId));
        owner = storage;
        resource = object;
        linkedResource->info = this;
        if (linkedResource->DefaultResourceFlag()) {
            CDSStreamReference<CDSFilterStream> slice(
                new CDSFilterStream(stream, offset, offset + length));
            CDSStreamReference<CDSSafeStream> threadStream(new CDSSafeStream(slice));
            streamable->Deserialize(threadStream);
            return object;
        }
        streamable->Deserialize(stream);
    } catch (CDSException*) {
        object->ReleaseObject();
        throw;
    }
    return object;
}
// !FUNC 0x00434760 END

// !FUNC 0x00434930 BEGIN
void* CDSResourceSign::CreateObject() {
    return new CDSResourceSign;
}
// !FUNC 0x00434930 END

// !FUNC 0x004349a0 BEGIN
// !FUNC 0x004349a0 END

// !FUNC 0x00401790 BEGIN
CDSStreamStorage::CDSStreamStorage(IDSStream* stream) {
    InitRootSafeStream(stream);
}
// !FUNC 0x00401790 END

// !FUNC 0x00434160 BEGIN
void CDSStreamStorage::InitRootSafeStream(IDSStream* stream) {
    try {
        source.Reset(new CDSSafeStream(stream));
        entries.Deserialize(source);
        dataOffset = source->TellPosition();
    } catch (CDSException*) {
        source.Clear();
        throw;
    }
}
// !FUNC 0x00434160 END
