# bulanci-decomp

[![Progress](https://decomp.dev/lofcz/bulanci-decomp?mode=shield&format=svg)](https://decomp.dev/lofcz/bulanci-decomp)

The C++ reconstruction of Bulánci builds a byte-identical Windows
executable using VC8 and the recovered link layout.

| __File__       | __Progress__ | __Size__      | __SHA1 hash__                              |
|----------------|------------|----------------|--------------------------------------------|
| `bulanci.exe`  | [decomp.dev/lofcz/bulanci-decomp](https://decomp.dev/lofcz/bulanci-decomp) | 22,445,318 B | `cab343aabc006a7ac8aef60901becb8bfd70d875` |

## Quick start

Use Python 3.10+, Ninja, Git, the [VC8 RTM toolchain](tools/msvc8/README.md)
and the [DirectX SDK libraries](tools/dxsdk_feb2007/README.md) in `tools/`.
Linux builds also need Wine with 32-bit support. Place the reference
executable at `orig/bulanci.exe` for the first build.

```sh
python scripts/build_game.py --exact
cmp orig/bulanci.exe build/exact/bulanci.exe
```

Run **`build/exact/bulanci.exe`** on Windows or with Wine. The build checks
the entire file before replacing this output. Its SHA-256 is
`2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39`.
The optional `cmp` command compares every byte on systems that provide it.

VC8 compiles the game and codecs. The fixed-layout linker in
[`scripts/pe_link.py`](scripts/pe_link.py) places their COFF sections,
CRT and SDK contributions using the symbol records in `config/bulanci/`.
It builds the PE headers, imports, exception tables and resource directory,
calculates the checksum and appends the pack. The intermediate VC8 link
provides the standard DOS stub. `build/exact/bulanci.layout.tsv` lists the
address, size and owner of each linked contribution.

To build without access to the original executable, run the first command
once and keep the exported icons, application manifest and game pack.
The second command needs only those assets, the source tree and toolchain.

```sh
python scripts/build_game.py --extract-assets build/assets
python scripts/build_game.py --exact --assets build/assets
```

`python scripts/pe_link_test.py` performs a clean build in a temporary
directory without `orig/`, compares it byte for byte and checks that a
changed source constant causes verification to fail.

## Development

`python scripts/build_game.py` produces a normal VC8 link at
`build/native/bulanci.exe` with its own address layout for development.
`python scripts/check_linked.py` checks that build against the reference.
See [the worker guide](docs/LEAVES.md) for per-function comparisons.

[Live progress](http://127.0.0.1:8765/) requires a local block export and
function queue. See [the coordinator instructions](docs/LEAVES.md#coordinator)
for setup. The legacy [pipeline](docs/DECOMP.md) and [module map](docs/MODULES.md)
describe the earlier scaffold.

## Asset unpacker

`tools/bulanci_unpack/` is an independent tool that decompresses the
custom "GZIP"+`.eap` resource container used inside `bulanci.exe`'s
overlay and the `tutorial.eap`/`.eapres` level files. It is not part of
the matching decomp pipeline; see
[`tools/bulanci_unpack/README.md`](tools/bulanci_unpack/README.md).

## decomp-goal-harness

`decomp-goal.toml` wires the project into
[`decomp-goal-harness`](https://github.com/lofcz/decomp-goal-harness)
via `scripts/oracle.py`. Once the harness is installed:

```shell
uv run decomp-goal run --repo C:\path\to\bulanci --unit _Globals
```

## License

The repository's own tooling and C++ source are distributed under the MIT
license (see `LICENSE`). Bundled [library sources](third_party/README.md)
retain their respective notices and licenses.
