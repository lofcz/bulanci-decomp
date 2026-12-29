"""Run python3 tests/teleport/test.py with the tests/raster Wine/Frida setup.

Compare an offline retail training run with the full VC8 endpoint constructor
in a second temporary copy. This exercises ordinary travel, not EH or the
standalone link. A passing replay confers no byte credit.
"""
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def candidate(leaf):
    image = leaf.reference_image()
    ctor = '??0CTeleportPoint@@QAE@PAVCBulanek@@PAVCGaming@@_N@Z'
    # The default constructor has the same base and secondary vtables.
    rows = (ROOT / 'config/bulanci/matches.jsonl').read_text().splitlines()
    base = next(r for r in map(json.loads, rows) if int(r['va'], 16) == 0x41a920)
    refs = dict(base['bindings'])
    refs.update({
        '__ehhandler$' + ctor: 0x4774f0,
        '___security_cookie': 0x4b0e44,
        '_DAT_004b3b88': 0x4b3b88,
        '_DAT_004b836c': 0x4b836c,
        '?CheckedCast@CDSObject@@QAEPAVIDSInterface@@I@Z': 0x42e9f0,
        '?BindSequence@IDSAnim@@QAEXPAVIDSVideoSource@@@Z': 0x438f90,
        '?SetTrack@IDSAnim@@QAEXHHPAI@Z': 0x4391e0,
        '?SetDepthOffset@CGameView@@QAEXH@Z': 0x418fe0,
    })
    obj = leaf.compile_unit(ROOT / base['source'])
    _, code = leaf.function(obj, 0x41c9a0, ctor, refs)
    original = leaf.original(0x41c9a0, 450)
    if len(code) != len(original) or image.count(original) != 1:
        raise ValueError('Expected one complete same-size constructor')
    return image.replace(original, code)


def capture():
    import frida

    work = Path.cwd()
    messages = queue.Queue()
    pid = frida.spawn([str(work / 'bulanci.exe')], cwd=str(work))
    try:
        session = frida.attach(pid)
        script = session.create_script((HERE / 'probe.js').read_text())
        script.on('message', lambda msg, data: messages.put((msg, data)))
        script.load()
        frida.resume(pid)
        finished = set()
        events = []
        while True:
            try:
                msg, data = messages.get(timeout=60)
            except queue.Empty:
                raise RuntimeError(f'Training stopped before landing. Events: {events}') from None
            if msg['type'] != 'send':
                raise RuntimeError(msg)
            event = msg['payload']
            if 'menu' in event or 'arena' in event:
                Path('menu.ready' if 'menu' in event else 'arena.ready').touch()
                continue
            if 'start' in event:
                Path('started').touch()
            events.append(event)
            if event.get('time') == 65535:
                finished.add(event['source'])
            if data is not None:
                Path(str(len(events)) + '.raw').write_bytes(data)
                if len(finished) == 2:
                    Path('events.json').write_text(json.dumps(events))
                    break
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def read_run(work):
    events = json.loads((work / 'events.json').read_text())
    start, = [e['start'] for e in events if 'start' in e]
    endpoints = {e['source']: e for e in events if 'bounds' in e}
    calls = {(e['source'], e['time']): e['player'] for e in events if 'time' in e}
    landing = calls[False, 0]
    if start == landing or calls[True, 65535] != landing:
        raise ValueError('Travel did not finish at the destination')
    frames = [(e['frame'], (work / f'{i}.raw').read_bytes())
              for i, e in enumerate(events, 1) if 'frame' in e]
    if frames[0][0] != start or frames[-1][0] != landing:
        raise ValueError('Missing visible departure or landing')
    crops = {}
    for source in (False, True):
        x, y, right, bottom = endpoints[source]['bounds']
        if not (0 <= x < right <= 800 and 0 <= y < bottom <= 600):
            raise ValueError('Portal outside training display')
        crops[source] = [b''.join(frame[1600*j+2*x:1600*j+2*right]
                                  for j in range(y, bottom)) for _, frame in frames]
    return (start, endpoints, calls), crops


def main():
    sys.path.insert(0, str(ROOT / 'scripts'))
    import match_leaf as leaf

    runtime = Path(os.environ.get('BULANCI_FRIDA_HOME', Path.home() / '.local/share/bulanci-frida'))
    env = dict(os.environ, WINEDEBUG='-all', WINEPREFIX=str(runtime / 'wine'),
               LIBGL_ALWAYS_SOFTWARE='1')
    runs = []
    for image in (leaf.reference_image(), candidate(leaf)):
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            print('Starting', 'replacement' if runs else 'reference', flush=True)
            (work / 'bulanci.exe').write_bytes(image)
            subprocess.run(['flock', '-o', runtime / 'trace.lock', 'xvfb-run', '-a', '-s',
                            '-screen 0 1280x1024x16', 'bash', HERE / 'training.sh',
                            runtime / 'python.exe', leaf.winpath(Path(__file__))],
                           cwd=work, env=env, check=True)
            runs.append(read_run(work))
    (expected, original), (actual, rebuilt) = runs
    if expected != actual:
        raise ValueError((expected, actual))
    # The training opponents move independently. Compare distinct presented
    # states across animation phases instead of matching wall-clock times.
    for source, label in ((True, 'departure'), (False, 'arrival')):
        matched = set(original[source]).intersection(rebuilt[source])
        print(label, len(matched), 'identical states')
        if len(matched) < 3 or original[source][-1] != rebuilt[source][-1]:
            raise ValueError(f'Insufficient matching {label} frames or different final image')
    print('Landed at', actual[2][False, 0])


if __name__ == '__main__':
    if os.name == 'nt':
        capture()
    else:
        main()
