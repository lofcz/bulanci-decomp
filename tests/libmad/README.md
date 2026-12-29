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
