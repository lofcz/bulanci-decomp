#include "CDynPtrArray.h"

// !FUNC 0x00436f20 BEGIN
/* 436F20-436F40 00020 */
void CDynPtrArray::AssignFromDesc(const CDynPtrArray& source) {
    size = 0;
    CDSPtrSlotVec::AssignFromDesc(source);
    size = source.size;
}
// !FUNC 0x00436f20 END
