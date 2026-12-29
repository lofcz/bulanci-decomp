#ifndef BULANCI_CDS_STREAMS_H
#define BULANCI_CDS_STREAMS_H

// The filter, memory and queue streams share the IDSStream interface.
// In registration order VC8 reuses the filter's IDSInterface base
// descriptors at +4 and +12 for both of the buffered stream types.
#include "CDSFilterStream.h"
#include "CDSEasyMemStream.h"
#include "CDSQueueStream.h"

#endif
