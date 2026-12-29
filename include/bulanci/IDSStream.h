#pragma once

#include "IDSInterface.h"
#include "CDSClassRegistry.h"
#include "CDsString.h"

class CDSEasyMemStream;

class __declspec(novtable) IDSStream : public IDSInterface {
public:
    enum { InterfaceId = 7 };
    enum OpenMode {
        Read = 0x01,
        Write = 0x02,
        Temporary = 0x04,
        Truncate = 0x08,
        Share = 0x10,
        Closed = 0x20
    };
    enum OperationError {
        OpenError, ReadError, WriteError, SeekError, SizeError,
        LockError, UnlockError, FlushError, ClosedError
    };
    enum SeekOrigin { SeekFromStart, SeekFromCurrent, SeekFromEnd };
    enum { UseCurrentPosition = -1, ToEnd = -1 };

    uint flags;

    IDSStream() : flags(Closed) {}

    virtual CDSClassRegistry* GetInterfaceTypeInfo();

    virtual void ReadBytes(void* buffer, uint size) = 0;
    virtual void WriteBytes(const void* buffer, uint size) = 0;
    virtual void Flush() = 0;
    virtual longlong GetSize() = 0;
    virtual longlong TellPosition() = 0;
    virtual void SetSize(longlong size) = 0;
    virtual void Seek(longlong offset, int origin) = 0;
    virtual void LockRegion(longlong offset, longlong size) = 0;
    virtual void UnlockRegion(longlong offset, longlong size) = 0;
    virtual CDsString GetStreamName() = 0;
    virtual void Close() = 0;

    void WriteString(CDsString text);
    void WriteLine(CDsString line, const wchar_t* separator);
    CDSObject* ReadObject();
    void WriteObject(CDSObject* object);

    struct CopyProgress {
        IDSStream* destination;
        ulonglong copied;
        ulonglong total;
    };
    typedef bool (__cdecl *ProgressCallback)(CopyProgress*, void*);

    void CopyBulk64(IDSStream* source, longlong size, ProgressCallback progress = 0,
                    void* context = 0);

    void RaiseUnsupportedOperation(uint error);

    CDSEasyMemStream* CreateFromSlice(longlong offset, int length = ToEnd);
};

STATIC_ASSERT(sizeof(IDSStream) == 8);

template<class T>
class CDSStreamReference {
    T* object;

    CDSStreamReference(const CDSStreamReference&);
    CDSStreamReference& operator=(const CDSStreamReference&);
public:
    explicit CDSStreamReference(T* value = 0) : object(value) {}
    CDSStreamReference(CDSObject* owner, const CDSClassRegistry& type) : object(0) {
        Attach(owner, type);
    }
    ~CDSStreamReference() {
        if (object)
            object->ReleaseObject();
    }

    T* operator->() const { return object; }
    operator T*() const { return object; }
    bool operator!() const { return object == 0; }
    void operator=(T* value) { object = value; }
    T* Attach(CDSObject* owner, const CDSClassRegistry& type) {
        if (owner)
            object = static_cast<T*>(owner->CheckedCast(type.id));
        return object;
    }

    void Reset(T* value) {
        if (object)
            object->ReleaseObject();
        object = value;
    }

    void Clear() { Reset(0); }
    T* Detach() {
        T* value = object;
        object = 0;
        return value;
    }
};

typedef CDSStreamReference<IDSStream> CDSStreamRef;
STATIC_ASSERT(sizeof(CDSStreamRef) == 4);
