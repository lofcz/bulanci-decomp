#include "IDSStream.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
// !PROLOGUE END

// !FUNC 0x00430c90 BEGIN
/* 430C90-430C9E 0000E */
void IDSStream::RaiseUnsupportedOperation(uint error) {
    _Globals::ThrowStreamErrorNoReturn(error, this, 120);
}
// !FUNC 0x00430c90 END
