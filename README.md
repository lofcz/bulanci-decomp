# bulanci-decomp

[![Progress](https://decomp.dev/lofcz/bulanci-decomp?mode=shield&format=svg)](https://decomp.dev/lofcz/bulanci-decomp)

WIP matching decompilation of Bulánci — a Czech
freeware game originally distributed for Windows.

The repository contains tooling, configuration, and stub C++ source for
recreating the byte-identical executable from source.

| __File__       | __Progress__ | __Size__      | __SHA1 hash__                              |
|----------------|------------|----------------|--------------------------------------------|
| `bulanci.exe`  | [decomp.dev/lofcz/bulanci-decomp](https://decomp.dev/lofcz/bulanci-decomp) | 22,445,318 B | `cab343aabc006a7ac8aef60901becb8bfd70d875` |

## Quick start

Follow [the worker guide](docs/LEAVES.md) to verify functions against
the supplied PE. These checks use the bundled VC8 compiler on Windows or
Linux with Wine.

```sh
python scripts/check_matches.py
python scripts/progress_server.py
```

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

The repository's own tooling, scripts, and stub C++ source are
distributed under the MIT license (see `LICENSE`).
