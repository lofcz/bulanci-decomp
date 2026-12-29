#include <stdio.h>
#include <synth.h>

/* The generated stream contains 160 frames at 128 kb/s and 44.1 kHz. */
int main(void) {
    static unsigned char input[70000 + MAD_BUFFER_GUARD];
    struct mad_stream stream;
    struct mad_frame frame;
    struct mad_synth synth;
    FILE *source, *result;
    size_t size;
    int status = 0;
    if (fopen_s(&source, "noise.bin", "rb"))
        return 1;
    size = fread(input, 1, sizeof(input) - MAD_BUFFER_GUARD, source);
    if (ferror(source) || !feof(source) || fclose(source))
        return 2;
    if (fopen_s(&result, "samples.bin", "wb"))
        return 3;
    mad_stream_init(&stream);
    mad_frame_init(&frame);
    mad_synth_init(&synth);
    mad_stream_buffer(&stream, input, size + MAD_BUFFER_GUARD);
    while (stream.next_frame < input + size) {
        const unsigned char *start = stream.next_frame;
        if (mad_frame_decode(&frame, &stream) || stream.next_frame <= start ||
            stream.next_frame > input + size) {
            status = 4;
            break;
        }
        mad_synth_frame(&synth, &frame);
        if (synth.pcm.channels != 2 || synth.pcm.samplerate != 44100 ||
            synth.pcm.length != 1152 ||
            fwrite(synth.pcm.samples, sizeof(synth.pcm.samples), 1, result) != 1) {
            status = 5;
            break;
        }
    }
    mad_synth_finish(&synth);
    mad_frame_finish(&frame);
    mad_stream_finish(&stream);
    return fclose(result) ? 6 : status;
}
