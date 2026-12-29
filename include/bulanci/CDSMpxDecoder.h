#ifndef BULANCI_CDS_MPX_DECODER_H
#define BULANCI_CDS_MPX_DECODER_H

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

    // !DECL 0x004465e0 BEGIN
    void ResetDecoderState();
    // !DECL 0x004465e0 END
    // !DECL 0x00446620 BEGIN
    void FinishFrame() throw();
    // !DECL 0x00446620 END

    // !DECL 0x00446640 BEGIN
    void ReinitDecoder();
    // !DECL 0x00446640 END
    // !DECL 0x004466c0 BEGIN
    bool RefillInputBuffer();
    // !DECL 0x004466c0 END
    // !DECL 0x00446770 BEGIN
    bool DecodeFrame();
    // !DECL 0x00446770 END

public:
    enum { ClassId = 0x2c };
    typedef short PcmSample;

    // !DECL 0x00446a00 BEGIN
    CDSMpxDecoder(IDSStream* source, uint length);
    // !DECL 0x00446a00 END
    // !DECL 0x00446940 BEGIN
    void ReadPCM(void* destination, uint size);
    // !DECL 0x00446940 END

    // !DECL 0x004468b0 BEGIN
    virtual ~CDSMpxDecoder();
    // !DECL 0x004468b0 END
    // !DECL 0x00446930 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00446930 END
    // !DECL 0x00446ae0 BEGIN
    // !DECL 0x00446ae0 END
};

STATIC_ASSERT(sizeof(CDSMpxDecoder) == 0x98c8);

#endif
