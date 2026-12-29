#pragma once

#include "CDSMemQueue.h"

extern "C" {
#include <synth.h>
}

class CDSMpxDecoder : public CDSObject {
    enum {
        InputBufferBytes = 16 * 1024,
        InitialPcmQueueBytes = 0x8014,
        PcmQueueGrowthBytes = 16 * 1024
    };

    mad_stream stream;
    mad_frame frame;
    mad_synth synth;
    LONGLONG dataOffset;
    uint encodedBytesRead;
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
    void QueuePcmSample(const int& sample) { pcmQueue.Write(&sample, sizeof(PcmSample)); }

public:
    enum { ClassId = 0x2c };
    static ClassRegEntry classInfo;
    typedef short PcmSample;

    CDSMpxDecoder(IDSStream* source, uint encodedLength);
    void ReadPCM(void* destination, uint size);

    virtual ~CDSMpxDecoder();
    virtual ClassRegEntry* GetObjectClassTable();
};

C_ASSERT(sizeof(CDSMpxDecoder) == 0x98c8);
