#include "CKeybShow.h"

// !FUNC 0x0040bbf0 BEGIN
/* 40BBF0-40BBF6 00006 */
char** CKeybShow::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b35b4);
}
// !FUNC 0x0040bbf0 END

// !FUNC 0x0040edb0 BEGIN
/* 40EDB0-40EE3D 0008D */
CKeybShow* CKeybShow::Allocate() {
    return new CKeybShow;
}
// !FUNC 0x0040edb0 END

