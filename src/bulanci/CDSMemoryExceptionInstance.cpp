#include "CDSMemoryException.h"

// !FUNC 0x0047d290 BEGIN
// VC8 initializes the preallocated exception and registers its cleanup.
CDSMemoryException CDSMemoryException::instance;
// !FUNC 0x0047d290 END

// !FUNC 0x0047ea50 BEGIN
// VC8 emits the atexit callback for instance.
// !FUNC 0x0047ea50 END
