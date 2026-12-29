"""Offline HUD regression. Run python3 tests/counter/test.py with the tests/raster setup.

Compare the retail and compiled Render methods in two disposable training
games. No byte matching credit or standalone executable link is implied.
"""
import os
from pathlib import Path
import queue
import struct
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def candidate(leaf):
    va = 0x427740
    refs = {
        '?dsApp@@3PAVCDSApp@@A': 0x4b3b88,
        '?FillRect@IDSImage@@QAEXPBUtagRECT@@IH@Z': 0x4365f0,
        '?BlitDispatch@IDSImage@@QAEXPBUtagRECT@@PAV1@0PBUBlitOptions@1@@Z': 0x4368d0,
    }
    obj = leaf.compile_unit(ROOT / 'src/bulanci/CNumCounter.cpp')
    _, code = leaf.function(obj, va, '?Render@CNumCounter@@UAEXXZ', refs)
    original = leaf.original(va, 381)
    image = leaf.reference_image()
    if not 0 < len(code) <= len(original) or image.count(original) != 1:
        raise ValueError('Compiled Render does not fit the retail function')
    start = image.index(original)
    return image[:start] + code + image[start + len(code):]


def capture():
    import frida

    messages = queue.Queue()
    pid = frida.spawn([str(Path.cwd() / 'bulanci.exe')], cwd=str(Path.cwd()))
    try:
        session = frida.attach(pid)
        script = session.create_script((HERE / 'probe.js').read_text())
        script.on('message', lambda msg, data: messages.put((msg, data)))
        script.load()
        frida.resume(pid)
        with open('frames.bin', 'wb') as output:
            while True:
                msg, frame = messages.get(timeout=60)
                if msg['type'] != 'send':
                    raise RuntimeError(msg)
                event = msg['payload']
                if event == 'complete':
                    break
                if isinstance(event, str):
                    Path({'menu': 'menu.ready', 'arena': 'arena.ready', 'started': 'started'}[event]).touch()
                    continue
                x, y, right, bottom = event['box']
                if len(frame) != 960000 or not (0 <= x < right <= 800 and 0 <= y < bottom <= 600):
                    raise ValueError('Invalid presented score frame')
                if (right - x, bottom - y) != (31, 13):
                    raise ValueError(event['box'])
                output.write(struct.pack('<6i', x, y, event['value'], *event['offsets']))
                for row in range(y, bottom):
                    output.write(frame[1600*row + 2*x:1600*row + 2*right])
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def compare(retail, candidate):
    fmt = '<6i403H'
    reference = list(struct.iter_unpack(fmt, retail))
    actual = list(struct.iter_unpack(fmt, candidate))
    # Three digits on a 130-pixel strip. Animate 999 -> 000 and back.
    expected = [(123, 13, 26, 39), (-123, 13, 26, 39), (999, 117, 117, 117)]
    forward = [*range(117, 130), 0]
    expected.extend((1000, n, n, n) for n in forward)
    expected.extend((999, n, n, n) for n in reversed(forward))
    expected.append((0, 0, 0, 0))
    if [r[2:6] for r in reference] != expected:
        raise ValueError('Missing retail scrolling states')
    if len(set(r[6:] for r in reference[3:17])) != len(forward):
        raise ValueError('Retail scroll did not move visibly')
    if sum(p >> 11 for p in reference[1][6:]) <= sum(p >> 11 for p in reference[0][6:]):
        raise ValueError('Missing negative score tint')
    for index, (a, b) in enumerate(zip(reference, actual, strict=True)):
        if a[:6] != b[:6]:
            raise ValueError(f'Frame {index}: {a[:6]} != {b[:6]}')
        for i, (p, q) in enumerate(zip(a[6:], b[6:])):
            if p != q:
                raise ValueError(f'Frame {index} at ({a[0]+i%31}, {a[1]+i//31}): {p:04x} != {q:04x}')
    print(len(reference), 'identical RGB565 HUD states including negative tint and both wraps')


def main():
    sys.path.insert(0, str(ROOT / 'scripts'))
    import match_leaf as leaf

    runtime = Path(os.environ.get('BULANCI_FRIDA_HOME', Path.home() / '.local/share/bulanci-frida'))
    env = dict(os.environ, WINEDEBUG='-all', WINEPREFIX=str(runtime / 'wine'), LIBGL_ALWAYS_SOFTWARE='1')
    runs = []
    for image in (leaf.reference_image(), candidate(leaf)):
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            (work / 'bulanci.exe').write_bytes(image)
            subprocess.run(['flock', '-o', runtime / 'trace.lock', 'xvfb-run', '-a', '-s',
                            '-screen 0 1280x1024x16', 'bash', HERE.parent / 'teleport/training.sh',
                            runtime / 'python.exe', leaf.winpath(Path(__file__))],
                           cwd=work, env=env, check=True, timeout=180)
            runs.append((work / 'frames.bin').read_bytes())
    compare(*runs)


if __name__ == '__main__':
    if os.name == 'nt':
        capture()
    else:
        main()
