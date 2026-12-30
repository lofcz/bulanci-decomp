import argparse

from builder import OUTPUT
from castle import castle
from fair import fair
from grove import grove
from mill import mill


def build():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    options = parser.parse_args()
    OUTPUT.mkdir(exist_ok=True, parents=True)
    for author in (mill, grove, fair, castle):
        arena = author()
        baked = arena.bake()
        path = OUTPUT / f"{arena.theme.lower()}.arena"
        if options.check:
            if not path.exists() or path.read_bytes() != baked:
                raise SystemExit(f"Outdated arena file: {path}")
        else:
            path.write_bytes(baked)


if __name__ == "__main__":
    build()
