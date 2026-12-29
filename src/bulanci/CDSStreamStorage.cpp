#include "CDSStreamStorage.h"
#include "GameText.h"
#include "CDSClassRegistry.h"
#include "CDSResourceException.h"
#include "CDSResourceSign.h"
#include "CDSStrmStgLoadingInfo.h"
#include "CDSStrmResInfo.h"
#include "CDSSimpleException.h"
#include "CDSSafeStream.h"

extern "C" __declspec(dllimport) DWORD __stdcall GetCurrentThreadId();
extern CDSClassRegistry storageInterface;

ClassRegEntry streamStorageClass(CDSStreamStorage::ClassId, &objectClass,
    CDSStreamStorage::CreateObject);

CDSInterfaceLink streamStorageInterface(&streamStorageClass, &storageInterface,
    CastClassInterface<CDSStreamStorage, IDSStorage>);

CDSInterfaceLink streamStorageReferenced(&streamStorageClass, &referencedInterface,
    CastClassInterface<CDSStreamStorage, IDSReferenced>);

ClassRegEntry* CDSStreamStorage::GetObjectClassTable() {
    return &streamStorageClass;
}

CDSStrmResInfo* CDSStreamStorage::GetInfo(uint key) {
    return FindResource(key);
}

CDSClassRegistry* IDSStorage::GetInterfaceTypeInfo() {
    return &storageInterface;
}

void CDSStreamStorage::ReleaseObject() {
    ReleaseRef();
}

int CDSStreamStorage::GetCount() {
    return entries.count;
}

CDSStrmResInfo* CDSStreamStorage::GetEntry(int index) {
    return EntryAt(index);
}

CDSStrmResInfo* CDSStreamStorage::FindResource(uint key) {
    CDSStrmResInfo search(key);
    int index = entries.CDSCollection_FindKeyIndex(&search, CompareKey);
    if (index < 0)
        CDSResourceException::ThrowMissingResource(key);
    return EntryAt(index);
}

CDSStreamStorage::CDSStreamStorage() {}

CDSStreamStorage::~CDSStreamStorage() {
    loaders.ClearChildren(true);
}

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

void* CDSStreamStorage::CreateObject() {
    return new CDSStreamStorage;
}

CDSObject* CDSStreamStorage::GetResource(uint key, IDSStorage* storage) {
    return LoadEntry(FindResource(key), storage);
}

CDSObject* CDSStreamStorage::GetResourceByIndex(int index, IDSStorage* storage) {
    return LoadEntry(static_cast<CDSStrmResInfo*>(entries[index]), storage);
}

void IDSResource::Detach() {
    CDSResInfo* linked = info;
    if (linked) {
        linked->resource = 0;
        linked->owner = 0;
        info = 0;
    }
}

int CDSStreamStorage::CompareKey(const void* first, const void* second) {
    const CDSStrmResInfo* left = *static_cast<const CDSStrmResInfo* const*>(first);
    const CDSStrmResInfo* right = *static_cast<const CDSStrmResInfo* const*>(second);
    return static_cast<int>(left->resourceKey - right->resourceKey);
}

void CDSResourceSign::Serialize(IDSStream* stream) {
    date.Write(stream);
    author.Write(stream);
    description.Write(stream);
    stream->WriteBytes(&signatureFlags, sizeof(signatureFlags));
}

CDSObject* CDSResInfo::RetainResource() {
    static_cast<IDSReferenced*>(resource->CheckedCast(IDSReferenced::InterfaceId))->AddRef();
    return resource;
}

void CDSResourceSign::Deserialize(IDSStream* stream) {
    date.Read(stream);
    author.Read(stream);
    description.Read(stream);
    CDate flagsIntroduced;
    flagsIntroduced.SetDate(2002, 3, 13);
    if (date.Packed() >= flagsIntroduced.Packed())
        stream->ReadBytes(&signatureFlags, sizeof(signatureFlags));
}

CDSResourceSign::CDSResourceSign() {}

ClassRegEntry* CDSResourceSign::GetObjectClassTable() {
    return &resourceSignClass;
}

void CDSResourceSign::ReleaseObject() {
    IDSReferenced::ReleaseRef();
}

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

void* CDSResourceSign::CreateObject() {
    return new CDSResourceSign;
}

CDSStreamStorage::CDSStreamStorage(IDSStream* stream) {
    InitRootSafeStream(stream);
}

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
