#include "CDSResourceSign.h"
#include "CDSStreamStorage.h"
#include "CDSStrmStgLoadingInfo.h"
#include "CDSStrmResInfo.h"
#include "CDSResInfo.h"
#include "CDSSafeStream.h"
#include "CDSResourceException.h"
#include "CDSSimpleException.h"
#include "GameText.h"

ClassRegEntry CDSStreamStorage::classInfo(ClassId, &CDSObject::classInfo,
    CreateObject);

CDSInterfaceLink CDSStreamStorage::storageLink(&classInfo, &IDSStorage::interfaceInfo,
    CastClassInterface<CDSStreamStorage, IDSStorage>);

CDSInterfaceLink CDSStreamStorage::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSStreamStorage, IDSReferenced>);

ClassRegEntry CDSStrmStgLoadingInfo::classInfo(ClassId, &CDSChained::classInfo,
    CreateObject);

ClassRegEntry CDSStrmResInfo::classInfo(ClassId, &CDSResInfo::classInfo,
    CreateObject);

CDSClassRegistry IDSResource::interfaceInfo(InterfaceId);

CDSClassRegistry IDSStorage::interfaceInfo(InterfaceId);

ClassRegEntry CDSResourceException::classInfo(ClassId, &CDSException::classInfo,
    CreateObject);

ClassRegEntry CDSResInfo::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSResInfo::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSResInfo, IDSStreamable>);

ClassRegEntry CDSResourceSign::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSResourceSign::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSStreamable>);

CDSInterfaceLink CDSResourceSign::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSResource>);

CDSInterfaceLink CDSResourceSign::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSReferenced>);

CDSStreamStorage::CDSStreamStorage() {}

CDSStreamStorage::CDSStreamStorage(IDSStream* stream) {
    InitRootSafeStream(stream);
}

CDSStreamStorage::~CDSStreamStorage() {
    loaders.ClearChildren(true);
}

ClassRegEntry* CDSStreamStorage::GetObjectClassTable() {
    return &classInfo;
}

void* CDSStreamStorage::CreateObject() {
    return new CDSStreamStorage;
}

void CDSStreamStorage::ReleaseObject() {
    ReleaseRef();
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

int CDSStreamStorage::GetCount() {
    return entries.count;
}

CDSStrmResInfo* CDSStreamStorage::GetEntry(int index) {
    return EntryAt(index);
}

CDSStrmResInfo* CDSStreamStorage::GetInfo(uint key) {
    return FindResource(key);
}

int CDSStreamStorage::CompareKey(const void* first, const void* second) {
    const CDSStrmResInfo* left = *static_cast<const CDSStrmResInfo* const*>(first);
    const CDSStrmResInfo* right = *static_cast<const CDSStrmResInfo* const*>(second);
    return static_cast<int>(left->GetResourceId() - right->GetResourceId());
}

CDSStrmResInfo* CDSStreamStorage::FindResource(uint key) {
    CDSStrmResInfo search(key);
    int index = entries.FindKey(&search, CompareKey);
    if (index < 0)
        CDSResourceException::ThrowMissingResource(key);
    return EntryAt(index);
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
    LONGLONG savedPosition;
    if (loader->depth++)
        savedPosition = source->TellPosition();
    source->Seek(info->GetStreamOffset() + dataOffset, IDSStream::SeekFromStart);
    uint classId;
    source->ReadBytes(&classId, sizeof(classId));
    if (classId != info->GetClassId())
        CDSSimpleException::Throw(
            CDSSimpleException::InvalidFormat, GameText::InvalidFileFormat);
    CDSObject* resource = info->LoadResource(source,
        info->GetStreamOffset() + dataOffset + sizeof(classId), info->GetPayloadSize(), storage);
    if (--loader->depth)
        source->Seek(savedPosition, IDSStream::SeekFromStart);
    return resource;
}

CDSObject* CDSStreamStorage::GetResource(uint key, IDSStorage* storage) {
    return LoadEntry(FindResource(key), storage);
}

CDSObject* CDSStreamStorage::GetResourceByIndex(int index, IDSStorage* storage) {
    return LoadEntry(static_cast<CDSStrmResInfo*>(entries[index]), storage);
}

ClassRegEntry* CDSStrmStgLoadingInfo::GetObjectClassTable() {
    return &classInfo;
}

void* CDSStrmStgLoadingInfo::CreateObject() {
    return new CDSStrmStgLoadingInfo;
}

ClassRegEntry* CDSStrmResInfo::GetObjectClassTable() {
    return &classInfo;
}

void* CDSStrmResInfo::CreateObject() {
    return new CDSStrmResInfo;
}

void CDSStrmResInfo::Serialize(IDSStream* stream) {
    CDSResInfo::Serialize(stream);
    stream->WriteBytes(&streamOffset, sizeof(streamOffset));
    stream->WriteBytes(&payloadSize, sizeof(payloadSize));
}

void CDSStrmResInfo::Deserialize(IDSStream* stream) {
    CDSResInfo::Deserialize(stream);
    stream->ReadBytes(&streamOffset, sizeof(streamOffset));
    stream->ReadBytes(&payloadSize, sizeof(payloadSize));
}

CDSClassRegistry* IDSResource::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

bool IDSResource::RequiresSeparateStream() {
    return false;
}

void IDSResource::Detach() {
    CDSResInfo* linked = info;
    if (linked) {
        linked->resource = 0;
        linked->owner = 0;
        info = 0;
    }
}

CDSClassRegistry* IDSStorage::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

CDSResInfo::~CDSResInfo() {
    DetachResource();
}

ClassRegEntry* CDSResInfo::GetObjectClassTable() {
    return &classInfo;
}

void* CDSResInfo::CreateObject() {
    return new CDSResInfo;
}

void CDSResInfo::Serialize(IDSStream* stream) {
    stream->WriteBytes(&resourceId, sizeof(resourceId));
    stream->WriteBytes(&classId, sizeof(classId));
}

void CDSResInfo::Deserialize(IDSStream* stream) {
    stream->ReadBytes(&resourceId, sizeof(resourceId));
    stream->ReadBytes(&classId, sizeof(classId));
}

CDSObject* CDSResInfo::RetainResource() {
    resource->CheckedCast<IDSReferenced>()->AddRef();
    return resource;
}

void CDSResInfo::DetachResource() {
    if (resource)
        resource->CheckedCast<IDSResource>()->Detach();
}

CDSObject* CDSResInfo::LoadResource(IDSStream* stream, LONGLONG offset, LONGLONG length,
                                    IDSStorage* storage) {
    CDSObject* object = static_cast<CDSObject*>(ClassRegEntry::InitializeByClassId(classId));
    try {
        IDSResource* linkedResource = object->CheckedCast<IDSResource>();
        IDSStreamable* streamable = object->CheckedCast<IDSStreamable>();
        owner = storage;
        resource = object;
        linkedResource->info = this;
        if (linkedResource->RequiresSeparateStream()) {
            CDSReference<CDSFilterStream> slice(
                new CDSFilterStream(stream, offset, offset + length));
            CDSReference<CDSSafeStream> threadStream(new CDSSafeStream(slice));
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

CDSResourceSign::CDSResourceSign() {}

ClassRegEntry* CDSResourceSign::GetObjectClassTable() {
    return &classInfo;
}

void* CDSResourceSign::CreateObject() {
    return new CDSResourceSign;
}

void CDSResourceSign::ReleaseObject() {
    IDSReferenced::ReleaseRef();
}

void CDSResourceSign::Serialize(IDSStream* stream) {
    date.Write(stream);
    content.Write(stream);
    copyright.Write(stream);
    stream->WriteBytes(&signatureFlags, sizeof(signatureFlags));
}

void CDSResourceSign::Deserialize(IDSStream* stream) {
    date.Read(stream);
    content.Read(stream);
    copyright.Read(stream);
    CDate flagsIntroduced;
    flagsIntroduced.SetDate(2002, 3, 13);
    if (date.Packed() >= flagsIntroduced.Packed())
        stream->ReadBytes(&signatureFlags, sizeof(signatureFlags));
}
