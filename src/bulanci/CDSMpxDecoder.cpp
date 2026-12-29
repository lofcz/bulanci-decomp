#include "CDSMpxDecoder.h"
#include "CDSClassRegistry.h"
#include "CDSMpx.h"
#include <string.h>

ClassRegEntry mpxDecoderClass(CDSMpxDecoder::ClassId, &objectClass, 0);

void CDSMpxDecoder::ResetDecoderState() {
    mad_stream_init(&stream);
    mad_frame_init(&frame);
    mad_synth_init(&synth);
    mad_stream_buffer(&stream, inputBuffer, 0);
}

void CDSMpxDecoder::FinishFrame() throw() {
    mad_frame_finish(&frame);
    mad_stream_finish(&stream);
}

void CDSMpxDecoder::ReinitDecoder() {
    FinishFrame();
    ResetDecoderState();
    bytesRead = 0;
    pcmQueue.Reset();
}

bool CDSMpxDecoder::RefillInputBuffer() {
    int retainedBytes = stream.bufend - stream.next_frame;
    if (retainedBytes > 0)
        memmove(inputBuffer, inputBuffer + InputBufferBytes - retainedBytes, retainedBytes);
    uint unreadBytes = encodedBytes - bytesRead;
    uint freeBytes = InputBufferBytes - retainedBytes;
    uint readBytes = freeBytes > unreadBytes ? unreadBytes : freeBytes;
    if (!readBytes)
        return false;
    input->Seek(dataOffset + bytesRead, IDSStream::SeekFromStart);
    input->ReadBytes(inputBuffer + retainedBytes, readBytes);
    mad_stream_buffer(&stream, inputBuffer, retainedBytes + readBytes);
    bytesRead += readBytes;
    return true;
}

bool CDSMpxDecoder::DecodeFrame() {
    while (mad_frame_decode(&frame, &stream) == -1) {
        if (stream.error == MAD_ERROR_BUFLEN && !RefillInputBuffer())
            return false;
    }
    if (!channels) {
        channels = MAD_NCHANNELS(&frame.header);
        sampleRate = frame.header.samplerate;
    }
    mad_synth_frame(&synth, &frame);
    const mad_pcm& pcm = synth.pcm;
    int samples = pcm.length;
    const mad_fixed_t* left = pcm.samples[0];
    const mad_fixed_t* right = pcm.samples[1];
    if (pcm.channels == 2) {
        while (samples--) {
            int sample = CDSMpx::QuantizeSample(*left++);
            pcmQueue.Write(&sample, sizeof(PcmSample));
            sample = CDSMpx::QuantizeSample(*right++);
            pcmQueue.Write(&sample, sizeof(PcmSample));
        }
    } else {
        while (samples--) {
            int sample = CDSMpx::QuantizeSample(*left++);
            pcmQueue.Write(&sample, sizeof(PcmSample));
        }
    }
    return true;
}

CDSMpxDecoder::~CDSMpxDecoder() {
    FinishFrame();
}

ClassRegEntry* CDSMpxDecoder::GetObjectClassTable() {
    return &mpxDecoderClass;
}

void CDSMpxDecoder::ReadPCM(void* destination, uint size) {
    uchar* next = static_cast<uchar*>(destination);
    while (size) {
        if (!DecodeFrame()) {
            ReinitDecoder();
            DecodeFrame();
        }
        uint availableBytes = pcmQueue.GetUsed();
        if (availableBytes > size)
            availableBytes = size;
        if (!availableBytes)
            break;
        pcmQueue.Read(next, availableBytes);
        next += availableBytes;
        size -= availableBytes;
    }
}

CDSMpxDecoder::CDSMpxDecoder(IDSStream* source, uint length) {
    ResetDecoderState();
    bytesRead = 0;
    encodedBytes = length;
    input.Reset(source);
    input->AddRef();
    dataOffset = input->TellPosition();
    channels = 0;
    sampleRate = 0;
    pcmQueue.Configure(InitialPcmQueueBytes, InputBufferBytes, false);
    DecodeFrame();
}
