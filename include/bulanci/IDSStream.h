#ifndef BULANCI_IDS_STREAM_H
#define BULANCI_IDS_STREAM_H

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

    // !DECL 0x00401620 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00401620 END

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

    // !DECL 0x00409110 BEGIN
    void WriteString(CDsString text);
    // !DECL 0x00409110 END
    // !DECL 0x0042a9c0 BEGIN
    void WriteLine(CDsString line, const wchar_t* separator);
    // !DECL 0x0042a9c0 END
    // !DECL 0x0042fd40 BEGIN
    CDSObject* ReadObject();
    // !DECL 0x0042fd40 END
    // !DECL 0x0042ff20 BEGIN
    void WriteObject(CDSObject* object);
    // !DECL 0x0042ff20 END

    struct CopyProgress {
        IDSStream* destination;
        ulonglong copied;
        ulonglong total;
    };
    typedef bool (__cdecl *ProgressCallback)(CopyProgress*, void*);

    // !DECL 0x0042fdf0 BEGIN
    void CopyBulk64(IDSStream* source, longlong size, ProgressCallback progress = 0,
                    void* context = 0);
    // !DECL 0x0042fdf0 END

    // !DECL 0x00430c90 BEGIN
    void RaiseUnsupportedOperation(uint error);
    // !DECL 0x00430c90 END

    // !DECL 0x00430e70 BEGIN
    CDSEasyMemStream* CreateFromSlice(longlong offset, int length = ToEnd);
    // !DECL 0x00430e70 END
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
    // !FUNC 0x004344c0 BEGIN
    ~CDSStreamReference() {
        if (object)
            object->ReleaseObject();
    }
    // !FUNC 0x004344c0 END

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

    // !FUNC 0x0040b540 BEGIN
    void Clear() { Reset(0); }
    // !FUNC 0x0040b540 END
    T* Detach() {
        T* value = object;
        object = 0;
        return value;
    }
};

typedef CDSStreamReference<IDSStream> CDSStreamRef;
STATIC_ASSERT(sizeof(CDSStreamRef) == 4);

#endif
