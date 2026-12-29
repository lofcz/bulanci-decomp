# Library inputs

These are byte-for-byte subsets of the original releases. The upstream README
and license notices accompany each subset. Run `sha256sum -c SHA256SUMS`
from this directory to check the sources and the separate build patches.

| Library | Original archive and SHA-256 | Game build |
| --- | --- | --- |
| [IJG JPEG 6b](https://www.ijg.org/files/jpegsr6b.zip) | `bf8ed96b55de0a7176f2e6f04ecaf55f6f3556f75efbc511fe8e0557ce2cb00b` | Fast integer DCT, engine callbacks, reduced diagnostics and C++ two-pass quantization with C linkage |
| [zlib 1.1.3](https://zlib.net/fossils/zlib-1.1.3.tar.gz) | `cae5847bc0e1cf113d3f70d037400da3e47c2e2b7b1c96b0b08447a5fbb906f4` | C++ prototypes with C linkage for deflate, inftrees and trees, C elsewhere |
| [libmad 0.15.1b](https://deb.debian.org/debian/pool/main/libm/libmad/libmad_0.15.1b.orig.tar.gz) | `bbfac3ed6bfbc2823d3775ebb931087371e142bb0e9bb1bee51a76a6e0078690` | Original MSVC `FPM_INTEL` backend, full Q28 window, byte-sized Huffman fields and a size argument on the unused timer formatter |

This software is based in part on the work of the Independent JPEG Group.
The JPEG defaults in `jcparam.c` declare chroma tables before luma and AC
before DC, preserving the original values and the game's linked table order.
The patches in `patches/` apply only to temporary build copies. The matched
sections alone cannot identify exact upstream revisions or unused APIs.
