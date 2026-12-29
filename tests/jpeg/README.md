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

This is a local binary comparison. It does not exercise the engine's image
decoder or encoder at runtime.
