"""Replay the explosion constructor and damage loop in a real training game.

Run python3 tests/explosion/test.py with the tests/raster Wine and Frida setup.
The disposable copies use the same arena seed and scheduler inputs after
detonation. This checks gameplay, not executable linking or byte equivalence.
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
PHASES = ('spark', 'growth', 'terminal', 'released', 'cleared')
CAPTURES = PHASES + ('before', 'after')


def candidate(leaf):
    rows = (ROOT / 'config/bulanci/matches.jsonl').read_text().splitlines()
    base = next(r for r in map(json.loads, rows) if int(r['va'], 16) == 0x41aad0)
    obj = leaf.compile_unit(ROOT / base['source'])
    image = leaf.reference_image()
    ctor = '??0CExplosion@@QAE@PBUtagRECT@@E@Z'
    refs = {k: int(str(v), 0) for k, v in base['bindings'].items()}
    refs.update({
        '__ehhandler$' + ctor: 0x4775a0,
        '___security_cookie': 0x4b0e44,
        '?dsApp@@3PAVCDSApp@@A': 0x4b3b88,
        '?interfaceInfo@IDSVideoSource@@2UCDSClassRegistry@@A': 0x4b836c,
        '?CheckedCast@CDSObject@@QAEPAVIDSInterface@@I@Z': 0x42e9f0,
        '?BindSequence@IDSAnim@@QAEXPAVIDSVideoSource@@@Z': 0x438f90,
        '?SetTrack@IDSAnim@@QAEXHHPAI@Z': 0x4391e0,
        '?GetPan@GameSound@@YAHPBUtagRECT@@@Z': 0x422500,
        '?effectsBank@GameSound@@3V?$CDSReference@VCDSAudioBank@@@@A': 0x4b3730,
        '?CreateSamplePlayer@GameSound@@YAPAVCDSAudioPlayer@@IPAVCDSAudioBank@@HHPAVIDSEventHandler@@_N@Z': 0x422430,
        '?PlayAndRelease@GameSound@@YAXPAVCDSAudioPlayer@@_N@Z': 0x4223c0,
        '?SetDepthOffset@CGameView@@QAEXH@Z': 0x418fe0,
    })
    damage = {
        '__chkstk': 0x447cb0,
        '?CollectEntitiesInRect@CGaming@@QAEHPBUtagRECT@@PAPAVCGameView@@_N@Z': 0x4183d0,
        '?DamageAtPoint@CExplosion@@QAE_NABVCDSRect@@QAPAVCGameView@@H_NH@Z': 0x41b250,
        '?directions@?2??ApplyAreaDamage@CExplosion@@QAEXXZ@4QBUStep@?1??12@QAEXXZ@B': 0x4828c8,
        '?CollectMinesInRect@CGaming@@QAEHPBUtagRECT@@PAPAVCGameView@@@Z': 0x41a2f0,
        '?ExplodeMine@CMina@@QAE_NXZ': 0x41e070,
    }
    for address, size, symbol, bindings in (
        (0x41ce30, 377, ctor, refs),
        (0x41e140, 380, '?ApplyAreaDamage@CExplosion@@QAEXXZ', damage),
    ):
        original = leaf.original(address, size)
        _, code = leaf.function(obj, address, symbol, bindings)
        if len(code) != size or image.count(original) != 1:
            raise ValueError(f'Cannot replay {symbol} in place')
        image = image.replace(original, code, 1)
    return image


def capture():
    import frida
    work = Path.cwd()
    messages = queue.Queue()
    pid = frida.spawn([str(work / 'bulanci.exe')], cwd=str(work))
    try:
        session = frida.attach(pid)
        step = int((work / 'step').read_text())
        script = session.create_script(f'const stepMs = {step};\n' + (HERE / 'probe.js').read_text())
        script.on('message', lambda message, data: messages.put((message, data)))
        script.load()
        frida.resume(pid)
        events = []
        while True:
            message, data = messages.get(timeout=60)
            if message['type'] != 'send':
                raise RuntimeError(message.get('stack', message))
            label = message['payload']
            if isinstance(label, dict):
                events.append(label)
            elif label in CAPTURES:
                (work / (label + '.rgb565')).write_bytes(data)
                if label == 'cleared':
                    (work / 'trace.json').write_text(json.dumps(events, indent=2))
                    (work / 'done').touch()
                    break
            elif label == 'menu':
                (work / 'menu').touch()
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


def run(leaf, image, name, step):
    runtime = Path(os.environ.get('BULANCI_FRIDA_HOME', Path.home() / '.local/share/bulanci-frida'))
    env = dict(os.environ, WINEDEBUG='-all', WINEPREFIX=str(runtime / 'wine'),
               LIBGL_ALWAYS_SOFTWARE='1')
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / 'bulanci.exe').write_bytes(image)
        (work / 'step').write_text(str(step))
        print(name, step, 'ms scheduler step', flush=True)
        subprocess.run(['flock', '-o', runtime / 'trace.lock', 'xvfb-run', '-a', '-s',
                        '-screen 0 1280x1024x16', 'bash', HERE / 'training.sh',
                        runtime / 'python.exe', leaf.winpath(Path(__file__))],
                       cwd=work, env=env, check=True)
        events = json.loads((work / 'trace.json').read_text())
        frames = {stage: (work / (stage + '.rgb565')).read_bytes() for stage in CAPTURES}
        if os.environ.get('EXPLOSION_FRAMES'):
            out = Path(os.environ['EXPLOSION_FRAMES']) / str(step) / name
            out.mkdir(parents=True, exist_ok=True)
            (out / 'trace.json').write_text(json.dumps(events, indent=2))
            for stage, pixels in frames.items():
                (out / (stage + '.rgb565')).write_bytes(pixels)
        return events, frames


def region(frame, rect):
    if len(frame) != 800 * 600 * 2:
        raise ValueError('Incomplete frame')
    l, t, r, b = rect
    return b''.join(frame[1600*y+2*max(l, 0):1600*y+2*min(r, 800)]
                    for y in range(max(t, 0), min(b, 600)))


def compare(original, rebuilt):
    events, frames = original
    actual, candidate_frames = rebuilt
    if events != actual:
        for expected, observed in zip(events, actual):
            if expected != observed:
                raise ValueError((expected, observed))
        raise ValueError(('event count', len(events), len(actual)))
    names = {e['event'] for e in events}
    required = {'detonated', 'blast', 'point', 'hit', 'death', 'score', 'panel',
                'mineDestructor', 'deletingDestructor'}
    if not required <= names:
        raise ValueError(('missing events', required - names))
    for actor in ('mine', 'explosion'):
        release = [e['event'] for e in events if e['args'] == [actor]]
        destructor = 'mineDestructor' if actor == 'mine' else 'deletingDestructor'
        if release != ['detach', 'unregister', 'release', destructor, 'released']:
            raise ValueError((actor, release))
    rect = next(e['args'][0] for e in events if e['event'] == 'blast')
    feather = next(e for e in events if e['event'] == 'feathers')
    print('Terminal draw', feather)
    for phase in PHASES:
        for area in (rect, [0, 500, 110, 600]):
            a = region(frames[phase], area)
            b = region(candidate_frames[phase], area)
            if not a or a != b:
                raise ValueError((phase, area, 'differing bytes', sum(x != y for x, y in zip(a, b))))
    if len({region(frames[key], rect) for key in ('spark', 'growth', 'cleared')}) != 3:
        raise ValueError('Missing visible explosion progression')
    for stage in ('before', 'after'):
        if region(frames[stage], rect) != region(candidate_frames[stage], rect):
            raise ValueError(('death layer', stage))
    print(len(events), 'matching timed events and five matching blast and HUD captures')
    return {k: memoryview(region(frames[k], rect)).cast('H') for k in ('before', 'after', 'terminal')}


def main():
    sys.path.insert(0, str(ROOT / 'scripts'))
    import match_leaf as leaf
    rebuilt = candidate(leaf)
    samples = []
    for step in (10, 15):
        samples.append(compare(run(leaf, leaf.reference_image(), 'retail', step),
                               run(leaf, rebuilt, 'candidate', step)))
    old, new = samples
    terminal = {i for i, (x, y) in enumerate(zip(old['terminal'], new['terminal'])) if x != y}
    feathers = {i for i, (x, y) in enumerate(zip(old['after'], new['after']))
                if x != y and (x != old['before'][i] or y != new['before'][i])}
    if not terminal or terminal != feathers:
        raise ValueError(('terminal differences', len(terminal), 'feather differences', len(feathers),
                          'unexplained', len(terminal ^ feathers)))
    print(len(terminal), 'terminal pixels explained by the death animation')


if __name__ == '__main__':
    if os.name == 'nt':
        capture()
    else:
        main()
