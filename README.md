# Bulánci

> [!TIP]
> **The byte-matching decompilation is complete.**
>
> This repository rebuilds the 32-bit Windows version of Bulánci from C and C++ source.
> Clean builds of versions 1.82 and 1.80 each match all **22,445,318 bytes** of the
> retail executable, including the PE headers, code, data, resources and game pack.

<a href="https://decomp.dev/lofcz/bulanci-decomp">
<img width="600" alt="image" src="https://github.com/user-attachments/assets/807abcff-36f1-4aa2-9fac-fb59b6bb109d" />
</a>

| Version | Reference file | SHA-256 |
|---|---|---|
| 1.82 (default) | `orig/versions/bulanci_v1.82.exe` | `8397b9c7ab9b8b71b8c94664c42b3f6f8e76b7284457f53ded9ab409b1cc5bc4` |
| 1.80 | `orig/bulanci.exe` | `2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39` |

## Play the Rust port

[Open Bulánci](open_bulanci/README.md) runs on desktop, Android and the web. The Rust port uses the original game data and includes [editable Luau scripts for all six built-in levels](open_bulanci/paks/base_levels/levels). Its wgpu client supports shared keyboards, LAN play, online rooms and match replays.

Open [Arenas](open_bulanci/docs/arenas.md) with **F4** for four new 3D maps, team play, 5v5 rounds, limited lives and 100-player Battle Royale. The observer dashboard can follow the action live or replay a recorded match.

## Rebuild the game

Install Python 3.10 or later, Git and Ninja. Set up the
[Visual C++ 2005 RTM toolchain](tools/msvc8/README.md) and
[DirectX SDK libraries](tools/dxsdk_feb2007/README.md) under `tools/`.
On Linux, use Wine with 32-bit support.

With the reference file in place, run the following command from the
repository root.

```sh
python scripts/build_game.py --exact
python scripts/build_game.py --exact --release 1.80
```

The playable output is **`build/exact-1.82/bulanci.exe`**, or
`build/exact/bulanci.exe` for 1.80. The build checks
the SHA-256 of the entire file before replacing a previous verified build.
To compare the files directly, use
`cmp orig/versions/bulanci_v1.82.exe build/exact-1.82/bulanci.exe`, or `fc.exe /b`
on Windows.

The versions differ in seven functions and the version text, marked with
`BULANCI_RELEASE` in the source. The [address map](config/bulanci/1.82.json)
translates the 1.80 ledgers for the later layout. The Objdiff report, Ghidra
scripts and runtime comparisons use 1.80, so build that version before
running them.

### Build with separate assets

The game uses three icon images, an icon group, an application manifest
and a 21,699,846-byte game pack from the reference file. Export them once
with the first command. The second command works in a clean source tree
without `orig/`.

```sh
python scripts/build_game.py --extract-assets build/assets
python scripts/build_game.py --exact --assets build/assets
```

The [clean-build test](scripts/pe_link_test.py) compiles in a temporary
directory with only the source, tools, layout records and exported assets.
It compares the result byte for byte, then changes a C++ constant and
checks that verification rejects the altered build.

## How the match works

VC8 compiles 209 objects from the [game and engine](src/bulanci/),
[headers](include/bulanci/) and [codec sources](third_party/README.md).
The image routines retain the original handwritten x86 kernels alongside
portable C++ implementations. The [fixed-layout linker](scripts/pe_link.py)
uses the [recovered symbol addresses](config/bulanci/) to relocate the
compiled sections and selected CRT and SDK library members. It generates
the PE tables and headers, calculates the checksum and appends the pack.

The link map `bulanci.layout.tsv` beside each exact build identifies all 7,316
contributions by address, size, group and symbol. For development,
`python scripts/build_game.py` produces a conventional VC8 link with its
own address layout at `build/native-1.82/bulanci.exe`, or in `build/native`
with `--release 1.80`.

## Final report

The [Objdiff report](report.json) records **100% matched code, data and
functions**, with all 215 units complete. The first two rows account for
the 3,323 functions compiled directly from source.

| Category | Units | Functions | Code bytes | Data bytes |
|---|---:|---:|---:|---:|
| Game and engine | 152 | 2,957 | 278,692 | 29,528 |
| Source-built codecs | 57 | 366 | 117,976 | 86,500 |
| VC8 compiler output | 4 | 467 | 12,924 | 76,682 |
| VC8 static library | 1 | 364 | 58,262 | 12,944 |
| Windows and DirectX SDKs | 1 | 3 | 18 | 7,844 |
| **Total** | **215** | **4,157** | **467,872** | **213,498** |

The [local dashboard](docs/LEAVES.md#coordinator) tracks 4,693 disassembly
ranges, including individual exception cleanups. Objdiff counts function
symbols and [omits `__unwind` labels](https://github.com/encounter/objdiff/blob/v3.7.1/objdiff-core/src/obj/read.rs#L136)
from that count. Their 11,892 bytes remain in the compared code sections.
The whole-file comparison also covers alignment, resources and the pack.

To regenerate the report, put [Objdiff CLI 3.7.1](https://github.com/encounter/objdiff/releases/tag/v3.7.1)
at `tools/objdiff-cli.exe` or set `OBJDIFF_CLI` to the executable path.

```sh
python scripts/progress_report.py
python scripts/progress_report.py --check
```

The first command rebuilds the exact executable and compares the two
images using paired Objdiff objects. The second checks the committed
report against the source function ledger and reconciles the totals.
The [GitHub Action](.github/workflows/progress.yml) runs that check before
uploading `report.json` as `bulanci_report` for [decomp.dev](https://decomp.dev/lofcz/bulanci-decomp).

## Project files

- [Matching guide](docs/LEAVES.md) covers individual functions and verification.
- [Format](docs/formats/), [gameplay](docs/gameplay/), [engine](docs/engine/) and [network](docs/netcode/) notes describe the original game.
- [Asset unpacker](tools/bulanci_unpack/README.md) reads the embedded game pack and level archives.
- [MIT license](LICENSE) covers the project's own code. [Third-party sources](third_party/README.md) retain their respective notices.
