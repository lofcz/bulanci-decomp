"""Run with the repo's Windows x86 Frida runtime, only on the disposable game copy."""

import hashlib
import json
from pathlib import Path
import queue
import sys

import frida

work = Path.cwd()
game = work / "bulanci.exe"
if (
    hashlib.sha256(game.read_bytes()).hexdigest()
    != "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39"
):
    raise ValueError("Unexpected game version")

events = queue.Queue()
bootstrap = """
function next() {
    recv('input', (message, data) => setImmediate(() => {
        next();
        const result = run(data);
        if (result) send({type:'result'}, result);
    }));
}
const init = Interceptor.attach(Process.mainModule.base.add(0x46550), {
    onLeave() {
        init.detach();
        next();
        send({type:'ready'});
    }
});
Interceptor.flush();
"""


def receive(kind):
    while True:
        event, data = events.get(timeout=90)
        if event["type"] != "send":
            raise RuntimeError(event.get("stack", event))
        payload = event["payload"]
        if payload["type"] == "failure":
            raise RuntimeError(payload)
        if payload["type"] == kind:
            if "counts" in payload:
                print(json.dumps(payload), flush=True)
            return data


def run(mode):
    source = "audit.js" if mode == "audit" else "frame.js"
    pid = frida.spawn([str(game)], cwd=str(work))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        script = session.create_script(
            Path(__file__).with_name(source).read_text() + "\n;" + bootstrap
        )
        script.on("message", lambda event, data: events.put((event, data)))
        script.load()
        frida.resume(pid)
        receive("ready")
        if mode == "audit":
            with open("input.bin", "rb") as inputs, open("original.bin", "wb") as outputs:
                while data := inputs.read(128 * 4352):
                    script.post({"type": "input"}, data)
                    outputs.write(receive("result"))
        else:
            dll = str(work / "reference.dll").encode("ascii") if mode == "replacement" else None
            script.post({"type": "input"}, dll)
            frame = receive("result")
            if len(frame) != 960000:
                raise ValueError("Incomplete RGB565 frame")
            Path(mode + ".raw").write_bytes(frame)
            print(mode, hashlib.sha256(frame).hexdigest(), flush=True)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass


run(sys.argv[1])
