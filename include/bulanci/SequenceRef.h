#ifndef BULANCI_SEQUENCE_REF_H
#define BULANCI_SEQUENCE_REF_H

#include "CDSFlxFile.h"
#include "CDSClassRegistry.h"

struct SequenceRef {
    IDSVideoSource* source;

    SequenceRef() : source(0) {}
    explicit SequenceRef(CDSObject* resource) : source(0) {
        Attach(resource);
    }

    void Clear() {
        if (source)
            source->Release();
        source = 0;
    }

    // Call Clear before acquiring the next resource.
    IDSVideoSource* Attach(CDSObject* resource) {
        if (resource)
            source = static_cast<IDSVideoSource*>(resource->CheckedCast(videoSourceInterface.id));
        return source;
    }
    ~SequenceRef() { if (source) source->Release(); }
};

#endif
