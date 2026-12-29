"""Run python tests/pickups/test.py [build/native] after build_game.py with the tests/raster runtime."""
import json
import os
from pathlib import Path
import queue
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
LABELS = {'world0', 'world1', 'world2', 'world3', 'ammo5', 'ammo4', 'ammo3'}


def capture():
    import frida
    messages = queue.Queue()
    pid = frida.spawn([str(Path.cwd() / 'bulanci.exe')], cwd=str(Path.cwd()))
    try:
        session = frida.attach(pid)
        script = session.create_script('const address = ' + Path('addresses').read_text() + ';\n' +
                                       (HERE / 'probe.js').read_text())
        script.on('message', lambda message, data: messages.put((message, data)))
        script.load()
        frida.resume(pid)
        missing = LABELS.copy()
        while missing:
            message, data = messages.get(timeout=40)
            if message['type'] != 'send':
                raise RuntimeError(message)
            label = message['payload']
            if label == 'menu':
                Path('menu').touch()
            elif label in missing:
                Path(label).write_bytes(data)
                missing.remove(label)
        Path('done').touch()
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def run(exe, addresses):
    import match_leaf
    runtime = Path(os.environ.get('BULANCI_FRIDA_HOME', Path.home() / '.local/share/bulanci-frida')).resolve()
    env = dict(os.environ, WINEDEBUG='-all', WINEPREFIX=str(runtime / 'wine'), LIBGL_ALWAYS_SOFTWARE='1')
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        shutil.copyfile(exe, work / 'bulanci.exe')
        (work / 'addresses').write_text(json.dumps(addresses))
        subprocess.run(['flock', '-o', runtime / 'trace.lock', 'xvfb-run', '-a', '-s',
                        '-screen 0 1280x1024x16', 'bash', Path('tests/explosion/training.sh').resolve(),
                        runtime / 'python.exe', match_leaf.winpath(Path(__file__))],
                       cwd=work, env=env, check=True)
        return {key: (work / key).read_bytes() for key in LABELS}


def crop(frame, x, y, w, h):
    assert len(frame) == 800 * 600 * 2
    return b''.join(frame[i:i + 2*w] for i in range(1600*y + 2*x, 1600*(y+h) + 2*x, 1600))


def main():
    sys.path.insert(0, 'scripts')
    import check_matches
    build = Path(sys.argv[1] if len(sys.argv) > 1 else 'build/native')
    rows = check_matches.submissions(True)
    symbols = {v: rows[v]['symbol'] for v in (0x424610, 0x41ff90, 0x41a0c0, 0x41d280, 0x41d2c0,
                                             0x42bda0, 0x42bc00, 0x429930)}
    symbols.update({0x4477df: '_srand', 0x426e10: '?Render@CShotCounter@@UAEXXZ'})
    linked = {}
    for line in (build / 'bulanci.map').read_text(errors='replace').splitlines():
        fields = line.split()
        if len(fields) >= 5 and fields[3] == 'f':
            linked[fields[1]] = int(fields[2], 16)
    native = {v: linked[name] for v, name in symbols.items()}
    pair = [run('orig/bulanci.exe', {v: v for v in symbols}), run(build / 'bulanci.exe', native)]
    for stage, box in [(1, (310, 220, 25, 26)), (1, (180, 240, 52, 24)),
                       (2, (330, 320, 52, 22)), (2, (140, 310, 52, 24))]:
        a, b = [[crop(frames[f'world{i}'], *box) for i in range(stage-1, stage+2)] for frames in pair]
        assert a == b and a[0] != a[1] and a[0] == a[2], box
    a, b = [[crop(frames[f'ammo{i}'], 18, 579, 84, 13) for i in (5, 4, 3)] for frames in pair]
    assert a == b and len(set(a)) == 3
    print('Four pickup regions before, during and after display and three ammo counts match retail.')


if __name__ == '__main__':
    capture() if os.name == 'nt' else main()
