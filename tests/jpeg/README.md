# JPEG replay

Run `python -B tests/jpeg/test.py` from the repository root with the reference
PE, bundled VC8 and Wine on Linux. The test stages the checksummed IJG port in
a temporary directory and builds the 39 units listed in the source manifest.

The test compares 260 functions against the PE. It uses the manifest bindings
to relocate code. For each constant reference it also subtracts the original
COFF addend from the PE operand, checks the resulting address against the
binding and compares the complete constant with the bytes at that address.
The 90 references resolve to 31 distinct constants totaling 2,236 bytes.
Huffman alignment gaps and two unused gamma literals receive no credit.

The native test links those same objects with the allocator and the stream,
memory and error callbacks from `CDSJpegImage.cpp`. It encodes an embedded
image with restart markers and compares every decoded pixel across standard
and optimized Huffman coding. It checks the stream prefix, multi-buffer reads,
abort, invalid decoder state and repeated destruction.

The fixture catches the error code and message index at the engine throw
boundary. Game exception allocation, rendering and file I/O are outside this
test. The separate `scripts/frida/jpeg_codec.py` compares engine output with
the original game.
