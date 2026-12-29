#ifndef BULANCI_SEQUENCE_REF_H
#define BULANCI_SEQUENCE_REF_H

#include "CDSFlxFile.h"
#include "CDSClassRegistry.h"

struct SequenceRef {
    IDSVideoSource* source;

    explicit SequenceRef(CDSObject* resource) : source(0) {
        if (resource)
            source = static_cast<IDSVideoSource*>(resource->CheckedCast(DAT_004b836c.id));
    }
    ~SequenceRef() { if (source) source->Release(); }
};

#endif
