# zlib 1.1.3 regression

Run `python -B tests/zlib/test.py` from the repository root with the project's
VC8 tools available. Non-Windows hosts also need Wine on PATH. The test uses
the same library preparation and compiler flags as the byte comparison tool.
It builds the ten library objects and a standalone C executable in temporary
storage. It does not need the game executable.

The three cases exercise stored, fixed Huffman and dynamic Huffman blocks at
compression levels 0, 1 and 9. The C program checks round trips, inflater reset
and rejection of a damaged Adler-32 checksum. Python independently decodes
the outputs and checks their block types and complete stream digests against
the verified VC8 build.
