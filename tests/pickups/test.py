"""Run python tests/pickups/test.py [build/native] after build_game.py."""
import argparse
import os
from pathlib import Path
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SITES = {'remove': 0x41A0C0, 'place': 0x41D280, 'bonus': 0x41D2C0, 'counter': 0x426E10}
PICKUPS = [(1, (310, 220, 25, 26)), (1, (180, 240, 52, 24)),
           (2, (330, 320, 52, 22)), (2, (140, 310, 52, 24))]


def crop(frame, x, y, w, h):
    return b''.join(frame[i:i + 2*w] for i in range(1600*y + 2*x, 1600*(y+h) + 2*x, 1600))


def verify(directory):
    import display_loop

    # run_pair has already checked every displayed pixel and the complete trace.
    # Also require real pickup animations, restored ground and a changing HUD.
    regions = {box: [set() for _ in range(4)] for _, box in PICKUPS}
    ammo = {}
    for row in display_loop.timeline(directory):
        if 'sha256' not in row:
            continue
        state = row['pickups']
        frame = (directory / display_loop.frame_name(row)).read_bytes()
        for box, samples in regions.items():
            samples[state['stage']].add(crop(frame, *box))
        count = state.get('ammo')
        if count in (5, 4, 3) and count not in ammo:
            ammo[count] = crop(frame, 18, 579, 84, 13)

    for stage, box in PICKUPS:
        before, during, after = regions[box][stage-1:stage+2]
        if len(before) != 1 or before != after:
            raise ValueError(f'Ground was not restored at {box}')
        if len(during) < 2 or not during.isdisjoint(before):
            raise ValueError(f'Expected an animated pickup at {box}')
    if list(ammo) != [5, 4, 3]:
        raise ValueError(f'Expected ammunition counts 5, 4, 3 in order, saw {list(ammo)}')
    if len(set(ammo.values())) != 3:
        raise ValueError('Ammunition changed without updating the displayed icons')
    print('Four pickup regions before, during and after display and three ammo counts match retail.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', nargs='?', type=Path, default=ROOT / 'build/native')
    parser.add_argument('--output', type=Path, help='keep displayed frames and traces')
    args = parser.parse_args()
    sys.path[:0] = [str(ROOT / 'scripts'), str(ROOT / 'scripts/frida')]
    import display_loop

    image = (args.build / 'bulanci.exe').read_bytes()
    sites = display_loop.addresses(image, args.build / 'bulanci.map', True, extra_sites=SITES)
    runtime = Path(os.environ.get('BULANCI_FRIDA_HOME', Path.home() / '.local/share/bulanci-frida')).resolve()
    with tempfile.TemporaryDirectory() as tmp:
        output = args.output or Path(tmp)
        display_loop.run_pair(image, sites, runtime, output, dict(training=True, interval=16, frames=120),
                              probe=HERE / 'probe.js')
        verify(output / 'reference')


if __name__ == '__main__':
    main()
