"""Run with the repo's Windows x86 Frida runtime, only on the disposable game copy."""

import hashlib
import json
from pathlib import Path
import queue
import sys

import frida

work = Path.cwd()
linked = sys.argv[1] == "linked"
layout = json.loads((work / "linked.json").read_text()) if linked else dict(
    sha256="2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39",
    init=0x46550, lut=0xb84f8, dispatch=0x368d0, grids=[0xb08c8 + 256*i for i in range(5)])
game = work / ("linked" if linked else "game") / "bulanci.exe"
if hashlib.sha256(game.read_bytes()).hexdigest() != layout["sha256"]:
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
const init = Interceptor.attach(Process.mainModule.base.add(layout.init), {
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
        if payload["type"] == "progress":
            print(payload["step"], flush=True)
        if payload["type"] == "menu":
            (work / "menu.ready").touch()
        if payload["type"] == kind:
            if "counts" in payload:
                print(json.dumps(payload), flush=True)
            return data


def run(mode):
    source = "audit.js" if mode == "audit" else "frame.js"
    pid = frida.spawn([str(game)], cwd=str(game.parent))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda reason, *_: events.put(({"type": reason}, None)))
        settings = "const dllPath = " + json.dumps(str(work / "reference.dll")) + ";\n"
        settings += "const scenario = " + json.dumps(mode) + ";\n"
        settings += "const layout = " + json.dumps(layout) + ";\n"
        script = session.create_script(
            settings + Path(__file__).with_name(source).read_text() + "\n;" + ("" if mode == "training" else bootstrap)
        )
        script.on("message", lambda event, data: events.put((event, data)))
        script.load()
        frida.resume(pid)
        if mode != "training":
            receive("ready")
        if mode == "audit":
            output = "linked.bin" if linked else "original.bin"
            with open("input.bin", "rb") as inputs, open(output, "wb") as outputs:
                while data := inputs.read(128 * 4352):
                    script.post({"type": "input"}, data)
                    result = receive("result")
                    if len(result) != 2 * len(data) or result[:len(data)] != result[len(data):]:
                        raise ValueError(f"VC8 mismatch in batch at byte {outputs.tell()}")
                    outputs.write(result[:len(data)])
        else:
            if mode != "training":
                script.post({"type": "input"})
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


run("audit" if linked else sys.argv[1])
