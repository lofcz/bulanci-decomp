# MPEG synthesis regression

Run `python -B tests/libmad/test.py` from the checkout with the repository VC8
tools and Wine on non-Windows hosts. The test generates 16 subband frames in
temporary storage and checks the combined state digest against the original
executable. The same filter history carries through the entire sequence.

For a direct byte comparison, install Unicorn 2.1.4 in the test environment
and run `python -B tests/libmad/test.py --reference` with `orig/bulanci.exe`
available. The test emulates only the pinned executable's synthesis routine
and its callees. It compares all 14,688 active PCM samples, unused output
space, channel counts, rates, lengths, phase and filter memory.

The cases cover Layers I, II and III, the Layer III low sampling frequency
extension, mono and stereo, and full and half output rates. They start
after bitstream decoding and end before the engine converts PCM to 16 bits.

## Read-only data

Run `python -B tests/libmad/data.py` with the original executable available.
This rebuilds seven VC8 units and compares the complete read-only sections
against the pinned executable. It resolves 59 local pointers from COFF
symbol offsets and three frame dispatch pointers from decoder entry points.
All 75,808 bytes are checked, including the relocated pointers. Inter-object
alignment, unlinked stream strings and the Layer II switch in executable
code are outside these sections.

## Decode a generated bitstream

Run `python -B tests/libmad/decode.py` to compile all eight portable VC8
library sources and decode 160 generated stereo Layer II noise frames at
44.1 kHz. The test converts the planar Q28 result to signed 16-bit stereo
and checks its digest against the original MPX decoder's ReadPCM output
for the same input with eight guard bytes. The reference read used 80
requests of 9,216 bytes. Only temporary files hold the generated samples.
This test covers the library through synthesis. It does not link the game
or exercise the engine's stream and queue classes.
