#include "CBulanci.h"

// !PROLOGUE BEGIN
#include "CDSHeapBuffer.h"
#include "CDSRegKeyException.h"
extern "C" __declspec(dllimport) long __stdcall RegOpenKeyExW(uint root, const wchar_t* subkey, DWORD options, uint access, uint* handle);
extern "C" __declspec(dllimport) long __stdcall RegSetValueExW(uint handle, const wchar_t* name, DWORD reserved, DWORD type, const BYTE* data, DWORD size);
extern "C" __declspec(dllimport) long __stdcall RegQueryValueExW(uint, const wchar_t*, DWORD*, DWORD*, BYTE*, DWORD*);
extern "C" __declspec(dllimport) long __stdcall RegCreateKeyExW(uint, const wchar_t*, DWORD, wchar_t*, DWORD, uint, void*, uint*, DWORD*);
extern "C" __declspec(dllimport) long __stdcall RegCloseKey(uint handle);
// !PROLOGUE END

// !FUNC 0x00437b00 BEGIN
/* 437B00-437B14 00014 */
void BulanciRegistry::Key::Close() {
    RegCloseKey(handle);
    handle = 0;
}
// !FUNC 0x00437b00 END

// !FUNC 0x00437d60 BEGIN
/* 437D60-437E1A 000BA */
void BulanciRegistry::Key::Create(uint root, CDsString subkey, uint access) {
    const wchar_t* name = subkey.Data();
    if (!name)
        name = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004b00c8);
    DWORD disposition;
    long result = RegCreateKeyExW(root, name, 0, 0, 0, access, 0, &handle, &disposition);
    if (result) {
        handle = 0;
        CDSRegKeyException::ThrowFromWin32(result, subkey);
    }
    path = subkey;
}
// !FUNC 0x00437d60 END

// !FUNC 0x00437e20 BEGIN
/* 437E20-437ECF 000AF */
void BulanciRegistry::Key::Open(uint root, CDsString subkey, uint access) {
    const wchar_t* name = subkey.Data();
    if (!name)
        name = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004b00c8);
    long result = RegOpenKeyExW(root, name, 0, access, &handle);
    if (result) {
        handle = 0;
        CDSRegKeyException::ThrowFromWin32(result, subkey);
    }
    path = subkey;
}
// !FUNC 0x00437e20 END

// !FUNC 0x00437ed0 BEGIN
/* 437ED0-437F3D 0006D */
void BulanciRegistry::Key::ThrowRegKeyException(long error, const wchar_t* name) {
    CDsString fullPath;
    fullPath.Format(L"%s\\%s", path.Data(), name);
    CDSRegKeyException::ThrowFromWin32(error, fullPath);
}
// !FUNC 0x00437ed0 END

// !FUNC 0x00437f40 BEGIN
/* 437F40-437FA2 00062 */
uint BulanciRegistry::Key::ReadDword(const wchar_t* name) {
    DWORD value, type;
    DWORD size = sizeof(value);
    long result = RegQueryValueExW(handle, name, 0, &type, reinterpret_cast<BYTE*>(&value), &size);
    if (result)
        ThrowRegKeyException(result, name);
    if (type != 4 && type != 5)
        ThrowRegKeyException(1012, name);
    return value;
}
// !FUNC 0x00437f40 END

// !FUNC 0x00437fb0 BEGIN
/* 437FB0-437FDF 0002F */
void BulanciRegistry::Key::WriteDword(const wchar_t* name, uint value) {
    const DWORD dword = 4;
    long error = RegSetValueExW(handle, name, 0, dword, reinterpret_cast<const BYTE*>(&value), sizeof(value));
    if (error)
        ThrowRegKeyException(error, name);
}
// !FUNC 0x00437fb0 END

// !FUNC 0x00437fe0 BEGIN
/* 437FE0-4380C0 000E0 */
void BulanciRegistry::Key::WriteBinary(const wchar_t* name, IDSStream* stream) {
    longlong position = stream->TellPosition();
    stream->Seek(0, 0);
    uint length = static_cast<uint>(stream->GetSize());
    CDSHeapBuffer bytes(length);
    stream->ReadBytes(bytes.get(), length);
    stream->Seek(position, 0);
    const DWORD binary = 3;
    long error = RegSetValueExW(handle, name, 0, binary, bytes.get(), length);
    if (error)
        ThrowRegKeyException(error, name);
}
// !FUNC 0x00437fe0 END

// !FUNC 0x00438160 BEGIN
/* 438160-4382BA 0015A */
void BulanciRegistry::Key::ReadBinary(const wchar_t* name, IDSStream* stream) {
    stream->SetSize(0);
    BYTE buffer[2048];
    DWORD size = sizeof(buffer);
    DWORD type;
    CDSHeapBuffer overflow;
    long error = RegQueryValueExW(handle, name, 0, &type, buffer, &size);
    if (error == 234) {
        overflow.allocate(size);
        error = RegQueryValueExW(handle, name, 0, &type, overflow.get(), &size);
    }
    if (error)
        ThrowRegKeyException(error, name);
    if (type != 3)
        ThrowRegKeyException(1012, name);
    if (overflow.get())
        stream->WriteBytes(overflow.get(), size);
    else
        stream->WriteBytes(buffer, size);
    stream->Seek(0, 0);
}
// !FUNC 0x00438160 END
