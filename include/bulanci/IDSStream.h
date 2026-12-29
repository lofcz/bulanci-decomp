#pragma once

#include "IDSInterface.h"
#include "CDSReference.h"
#include "CDsString.h"

class CDSFilterStream;
class CDSEasyMemStream;

class __declspec(novtable) IDSStream : public IDSInterface {
public:
    enum { InterfaceId = 7 };
    static CDSClassRegistry interfaceInfo;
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
    virtual LONGLONG GetSize() = 0;
    virtual LONGLONG TellPosition() = 0;
    virtual void SetSize(LONGLONG size) = 0;
    virtual void Seek(LONGLONG offset, int origin) = 0;
    virtual void LockRegion(LONGLONG offset, LONGLONG size) = 0;
    virtual void UnlockRegion(LONGLONG offset, LONGLONG size) = 0;
    virtual CDsString GetStreamName() = 0;
    virtual void Close() = 0;

    template<class T>
    void ReadValue(T& value) { ReadBytes(&value, sizeof(value)); }

    template<class T>
    void WriteValue(const T& value) { WriteBytes(&value, sizeof(value)); }

    void WriteString(CDsString text);
    void WriteLine(CDsString line, const wchar_t* separator);
    CDSObject* ReadObject();
    void WriteObject(CDSObject* object);

    struct CopyProgress {
        IDSStream* destination;
        ULONGLONG copied;
        ULONGLONG total;
    };
    typedef bool (__cdecl *ProgressCallback)(CopyProgress*, void*);

    void CopyBulk64(IDSStream* source, LONGLONG size, ProgressCallback progress = 0, void* context = 0);

    void RaiseUnsupportedOperation(OperationError error);

    CDSEasyMemStream* CreateFromSlice(LONGLONG offset, int length = ToEnd);
};

C_ASSERT(sizeof(IDSStream) == 8);

typedef CDSReference<IDSStream> CDSStreamRef;
C_ASSERT(sizeof(CDSStreamRef) == 4);
