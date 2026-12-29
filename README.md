# bulanci-decomp

[![Progress](https://decomp.dev/lofcz/bulanci-decomp?mode=shield&format=svg)](https://decomp.dev/lofcz/bulanci-decomp)

WIP matching decompilation of Bulánci — a Czech
freeware game originally distributed for Windows.

The C++ reconstruction builds a standalone game. Byte matching is still in
progress. The match ledger records verified code ranges separately from
runtime comparisons.

| __File__       | __Progress__ | __Size__      | __SHA1 hash__                              |
|----------------|------------|----------------|--------------------------------------------|
| `bulanci.exe`  | [decomp.dev/lofcz/bulanci-decomp](https://decomp.dev/lofcz/bulanci-decomp) | 22,445,318 B | `cab343aabc006a7ac8aef60901becb8bfd70d875` |

## Quick start

Place the reference executable at `orig/bulanci.exe`. Use Python 3.10+,
Ninja, the Python `ninja_syntax` module, Git and the bundled VC8 tools.
Linux builds also need Wine with 32-bit support.

```sh
python scripts/build_game.py
python scripts/check_matches.py
python scripts/progress_server.py
```

Run `build/native/bulanci.exe` on Windows or with Wine. Its game code is
compiled from source. The build reuses the supplied icons, manifest and
embedded data pack, then checks the linked startup order against retail.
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
