#include "CDSStreamStorage.h"

// !PROLOGUE BEGIN
#include "CDSResourceException.h"
#include "CDSStrmStgLoadingInfo.h"
#include "CDSStrmResInfo.h"
#include "CDSSimpleException.h"
#include "CDSSafeStream.h"

extern "C" __declspec(dllimport) DWORD __stdcall GetCurrentThreadId();
// !PROLOGUE END

// !FUNC 0x00401850 BEGIN
/* 401850-401856 00006 */
char** CDSStreamStorage::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7eb0);
}
// !FUNC 0x00401850 END

// !FUNC 0x00401860 BEGIN
/* 401860-401868 00008 */
CDSStrmResInfo* CDSStreamStorage::GetInfo(uint key) {
    return FindResource(key);
}
// !FUNC 0x00401860 END

// !FUNC 0x004018b0 BEGIN
/* 4018B0-4018B6 00006 */
uchar* IDSStorage::GetInterfaceTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7f0c);
}
// !FUNC 0x004018b0 END

// !FUNC 0x004018c0 BEGIN
/* 4018C0-4018E9 00029 */
void CDSStreamStorage::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x004018c0 END

// !FUNC 0x004339c0 BEGIN
/* 4339C0-4339C4 00004 */
int CDSStreamStorage::GetCount() {
    return entries.count;
}
// !FUNC 0x004339c0 END

// !FUNC 0x004339d0 BEGIN
/* 4339D0-4339DD 0000D */
CDSStrmResInfo* CDSStreamStorage::GetEntry(int index) {
    return static_cast<CDSStrmResInfo*>(entries.items[index]);
}
// !FUNC 0x004339d0 END

// !FUNC 0x00433cb0 BEGIN
/* 433CB0-433D53 000A3 */
CDSStrmResInfo* CDSStreamStorage::FindResource(uint key) {
    CDSStrmResInfo search(key);
    int index = entries.CDSCollection_FindKeyIndex(&search, CompareKey);
    if (index < 0)
        CDSResourceException::ThrowMissingResource(key);
    return static_cast<CDSStrmResInfo*>(entries.items[index]);
}
// !FUNC 0x00433cb0 END

// !FUNC 0x00433e60 BEGIN
/* 433E60-433EFF 0009F */
CDSStreamStorage::~CDSStreamStorage() {
    loaders.ClearChildren(true);
}
// !FUNC 0x00433e60 END

// !FUNC 0x00433f00 BEGIN
/* 433F00-433F68 00068 */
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
/* 433F70-4340B8 00148 */
CDSRegisteredObject* CDSStreamStorage::LoadEntry(CDSStrmResInfo* info, IDSStorage* storage) {
    CDSLockGuard guard(&lock);
    if (info->resource)
        return info->RetainResource();
    if (!storage)
        storage = this;
    CDSStrmStgLoadingInfo* loader = GetThreadLoader();
    longlong saved;
    if (loader->depth++)
        saved = source->TellPosition();
    source->Seek(info->GetStreamOffset() + dataOffset, 0);
    uint classId;
    source->ReadBytes(&classId, sizeof(classId));
    if (classId != info->classId)
        CDSSimpleException::CDSSimpleException_Throw(9, 11);
    CDSRegisteredObject* resource = info->LoadResource(source, info->GetStreamOffset() + dataOffset + sizeof(classId),
                                                      info->GetStoredSize(), storage);
    if (--loader->depth)
        source->Seek(saved, 0);
    return resource;
}
// !FUNC 0x00433f70 END

// !FUNC 0x00434110 BEGIN
/* 434110-434131 00021 */
CDSRegisteredObject* CDSStreamStorage::GetResource(uint key, IDSStorage* storage) {
    return LoadEntry(FindResource(key), storage);
}
// !FUNC 0x00434110 END

// !FUNC 0x00434140 BEGIN
/* 434140-434158 00018 */
CDSRegisteredObject* CDSStreamStorage::GetResourceByIndex(int index, IDSStorage* storage) {
    void*& entry = entries.items[index];
    return LoadEntry(static_cast<CDSStrmResInfo*>(entry), storage);
}
// !FUNC 0x00434140 END

// !FUNC 0x004342f0 BEGIN
/* 4342F0-434305 00015 */
int CDSStreamStorage::CompareKey(const void* first, const void* second) {
    const CDSStrmResInfo* left = *static_cast<const CDSStrmResInfo* const*>(first);
    const CDSStrmResInfo* right = *static_cast<const CDSStrmResInfo* const*>(second);
    return static_cast<int>(left->resourceKey - right->resourceKey);
}
// !FUNC 0x004342f0 END

// !FUNC 0x00434380 BEGIN
/* 434380-434396 00016 */
CDSRegisteredObject* CDSResInfo::RetainResource() {
    static_cast<IDSReferenced*>(resource->CheckedCast(1))->AddRef();
    return resource;
}
// !FUNC 0x00434380 END

// !FUNC 0x00434760 BEGIN
/* 434760-4348DE 0017E */
CDSRegisteredObject* CDSResInfo::LoadResource(IDSStream* stream, longlong offset, longlong length,
                                            IDSStorage* storage) {
    CDSRegisteredObject* object = static_cast<CDSRegisteredObject*>(ClassRegEntry::InitializeByClassId(classId));
    try {
        IDSResource* loaded = static_cast<IDSResource*>(object->CheckedCast(9));
        IDSStreamable* content = static_cast<IDSStreamable*>(object->CheckedCast(6));
        owner = storage;
        resource = object;
        loaded->info = this;
        if (loaded->DefaultResourceFlag()) {
            CDSStreamReference<CDSFilterStream> slice(new CDSFilterStream(stream, offset, offset + length));
            CDSStreamReference<CDSSafeStream> safe(new CDSSafeStream(slice));
            content->Deserialize(safe);
            return object;
        }
        content->Deserialize(stream);
    } catch (CDSException*) {
        object->objectVtable->release(object);
        throw;
    }
    return object;
}
// !FUNC 0x00434760 END

// !FUNC 0x00401790 BEGIN
/* 401790-401841 000B1 */
CDSStreamStorage::CDSStreamStorage(IDSStream* stream) {
    InitRootSafeStream(stream);
}
// !FUNC 0x00401790 END

// !FUNC 0x00434160 BEGIN
/* 434160-434221 000C1 */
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

