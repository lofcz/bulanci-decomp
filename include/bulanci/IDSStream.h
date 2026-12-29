#ifndef BULANCI_IDS_STREAM_H
#define BULANCI_IDS_STREAM_H

#include "IDSInterface.h"
#include "CDSClassRegistry.h"
#include "CDsString.h"

class CDSEasyMemStream;

// The same stream slots are present on the memory, compression and filter
// streams at 0x4803dc, 0x480594 and 0x4870fc respectively.
// The type descriptor at 0x4ae29c belongs only to derived class hierarchies.
class __declspec(novtable) IDSStream : public IDSInterface {
public:
    enum { Closed = 0x20 };
    // Callers supply one of the three origins. The memory, filter and
    // compression stream implementations have no fallback for other values.
    enum SeekOrigin { SeekFromStart, SeekFromCurrent, SeekFromEnd };
    uint flags;

    IDSStream() : flags(Closed) {}

    // !DECL 0x00401620 BEGIN
    /* 401620 */ virtual uchar* GetInterfaceTypeInfo();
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
    /* 409110 */ void WriteString(CDsString text);
    // !DECL 0x00409110 END
    // !DECL 0x0042a9c0 BEGIN
    /* 42A9C0 */ void WriteLine(CDsString line, const wchar_t* separator);
    // !DECL 0x0042a9c0 END
    // !DECL 0x0042fd40 BEGIN
    /* 42FD40 */ CDSRegisteredObject* ReadObject();
    // !DECL 0x0042fd40 END
    // !DECL 0x0042ff20 BEGIN
    /* 42FF20 */ void WriteObject(CDSRegisteredObject* object);
    // !DECL 0x0042ff20 END

    struct CopyProgress {
        IDSStream* destination;
        ulonglong copied;
        ulonglong total;
    };
    typedef bool (__cdecl *ProgressCallback)(CopyProgress*, void*);

    // !DECL 0x0042fdf0 BEGIN
    /* 42FDF0 */ void CopyBulk64(IDSStream* source, longlong size, ProgressCallback progress = 0,
                                void* context = 0);
    // !DECL 0x0042fdf0 END

    // !DECL 0x00430c90 BEGIN
    /* 430C90 */ void RaiseUnsupportedOperation(uint error);
    // !DECL 0x00430c90 END

    // !DECL 0x00430e70 BEGIN
    /* 430E70 */ CDSEasyMemStream* CreateFromSlice(longlong offset, int length);
    // !DECL 0x00430e70 END
};

STATIC_ASSERT(sizeof(IDSStream) == 8);

template<class T>
class CDSStreamReference {
    T* stream;
    CDSStreamReference(const CDSStreamReference&);
    CDSStreamReference& operator=(const CDSStreamReference&);

public:
    explicit CDSStreamReference(T* value = 0) : stream(value) {}
    CDSStreamReference(CDSRegisteredObject* owner, const CDSClassRegistry& type) : stream(0) {
        if (owner)
            stream = static_cast<T*>(owner->CheckedCast(type.id));
    }
    // !FUNC 0x004344c0 BEGIN
    /* 4344C0-4344CE 0000E */
    ~CDSStreamReference() {
        if (stream)
            stream->ReleaseObject();
    }
    // !FUNC 0x004344c0 END

    T* operator->() const { return stream; }
    operator T*() const { return stream; }
    bool operator!() const { return stream == 0; }
    void operator=(T* value) { stream = value; }
    void Reset(T* value) {
        if (stream)
            stream->ReleaseObject();
        stream = value;
    }

    // !FUNC 0x0040b540 BEGIN
    /* 40B540-40B558 00018 */
    void Clear() { Reset(0); }
    // !FUNC 0x0040b540 END
    T* Detach() {
        T* value = stream;
        stream = 0;
        return value;
    }
};

typedef CDSStreamReference<IDSStream> CDSStreamRef;
STATIC_ASSERT(sizeof(CDSStreamRef) == 4);

#endif
