#pragma once

#include "CDSMemQueue.h"

extern "C" {
#include <synth.h>
}

class CDSMpxDecoder : public CDSObject {
    enum { InputBufferBytes = 16 * 1024, InitialPcmQueueBytes = 0x8014 };

    mad_stream stream;
    mad_frame frame;
    mad_synth synth;
    longlong dataOffset;
    uint bytesRead;
    uint encodedBytes;
    CDSStreamRef input;
    CDSMemQueue pcmQueue;
    uchar inputBuffer[InputBufferBytes];
    int channels;
    int sampleRate;

    void ResetDecoderState();
    void FinishFrame() throw();

    void ReinitDecoder();
    bool RefillInputBuffer();
    bool DecodeFrame();
public:
    enum { ClassId = 0x2c };
    static ClassRegEntry classInfo;
    typedef short PcmSample;

    CDSMpxDecoder(IDSStream* source, uint length);
    void ReadPCM(void* destination, uint size);

    virtual ~CDSMpxDecoder();
    virtual ClassRegEntry* GetObjectClassTable();
};

STATIC_ASSERT(sizeof(CDSMpxDecoder) == 0x98c8);
