#include "CBulanci.h"
#include "CDSHeapBuffer.h"
#include "CDSRegKeyException.h"

const wchar_t* emptyRegistryText = L"";

BulanciRegistry::Key::Key(HKEY root, CDsString subkey, REGSAM access) : handle(0) {
    Create(root, subkey, access);
}

void BulanciRegistry::Key::Close() {
    RegCloseKey(handle);
    handle = 0;
}

void BulanciRegistry::Key::Create(HKEY root, CDsString subkey, REGSAM access) {
    const wchar_t* name = subkey.Data();
    if (!name)
        name = emptyRegistryText;
    DWORD disposition;
    LONG status = RegCreateKeyExW(root, name, 0, 0, REG_OPTION_NON_VOLATILE,
                                     access, 0, &handle, &disposition);
    if (status != ERROR_SUCCESS) {
        handle = 0;
        CDSRegKeyException::ThrowFromWin32(status, subkey);
    }
    path = subkey;
}

void BulanciRegistry::Key::Open(HKEY root, CDsString subkey, REGSAM access) {
    const wchar_t* name = subkey.Data();
    if (!name)
        name = emptyRegistryText;
    LONG status = RegOpenKeyExW(root, name, 0, access, &handle);
    if (status != ERROR_SUCCESS) {
        handle = 0;
        CDSRegKeyException::ThrowFromWin32(status, subkey);
    }
    path = subkey;
}

void BulanciRegistry::Key::ThrowRegKeyException(LONG error, const wchar_t* name) {
    CDsString fullPath;
    fullPath.Format(L"%s\\%s", path.Data(), name);
    CDSRegKeyException::ThrowFromWin32(error, fullPath);
}

uint BulanciRegistry::Key::ReadDword(const wchar_t* name) {
    DWORD value, type;
    DWORD size = sizeof(value);
    LONG status = RegQueryValueExW(handle, name, 0, &type, reinterpret_cast<BYTE*>(&value), &size);
    if (status != ERROR_SUCCESS)
        ThrowRegKeyException(status, name);
    if (type != REG_DWORD && type != REG_DWORD_BIG_ENDIAN)
        ThrowRegKeyException(ERROR_CANTREAD, name);
    return value;
}

void BulanciRegistry::Key::WriteDword(const wchar_t* name, uint value) {
    LONG status = RegSetValueExW(handle, name, 0, REG_DWORD,
                                    reinterpret_cast<const BYTE*>(&value), sizeof(value));
    if (status != ERROR_SUCCESS)
        ThrowRegKeyException(status, name);
}

void BulanciRegistry::Key::WriteBinary(const wchar_t* name, IDSStream* stream) {
    longlong savedPosition = stream->TellPosition();
    stream->Seek(0, IDSStream::SeekFromStart);
    uint length = static_cast<uint>(stream->GetSize());
    CDSHeapBuffer bytes(length);
    stream->ReadBytes(bytes.get(), length);
    stream->Seek(savedPosition, IDSStream::SeekFromStart);
    LONG status = RegSetValueExW(handle, name, 0, REG_BINARY, bytes.get(), length);
    if (status != ERROR_SUCCESS)
        ThrowRegKeyException(status, name);
}

void BulanciRegistry::Key::ReadBinary(const wchar_t* name, IDSStream* stream) {
    stream->SetSize(0);
    BYTE buffer[2 * 1024];
    DWORD size = sizeof(buffer);
    DWORD type;
    CDSHeapBuffer overflow;
    LONG status = RegQueryValueExW(handle, name, 0, &type, buffer, &size);
    if (status == ERROR_MORE_DATA) {
        overflow.allocate(size);
        status = RegQueryValueExW(handle, name, 0, &type, overflow.get(), &size);
    }
    if (status != ERROR_SUCCESS)
        ThrowRegKeyException(status, name);
    if (type != REG_BINARY)
        ThrowRegKeyException(ERROR_CANTREAD, name);
    if (overflow.get())
        stream->WriteBytes(overflow.get(), size);
    else
        stream->WriteBytes(buffer, size);
    stream->Seek(0, IDSStream::SeekFromStart);
}
