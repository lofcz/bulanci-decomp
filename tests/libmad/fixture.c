#include <stdio.h>
#include <synth.h>

int main(void) {
    struct mad_frame frame;
    struct mad_synth synth = {0};
    FILE *input, *output;
    size_t size;

    if (fopen_s(&input, "frames.bin", "rb") ||
        fopen_s(&output, "states.bin", "wb"))
        return 1;
    while ((size = fread(&frame, 1, sizeof frame, input)) != 0) {
        if (size != sizeof frame)
            return 2;
        mad_synth_frame(&synth, &frame);
        if (fwrite(&synth, 1, sizeof synth, output) != sizeof synth)
            return 3;
    }
    return ferror(input) || fclose(input) || fclose(output);
}
