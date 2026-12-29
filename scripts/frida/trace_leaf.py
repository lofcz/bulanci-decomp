"""Capture raw x86 call/return observations in the supplied Bulanci release.

Run with Windows Python and pip install frida. From the project root:
    python scripts/frida/trace_leaf.py 0x44e9ae --hits 1 --timeout 15
    python scripts/frida/trace_leaf.py 0x401060 --stack 4 > calls.jsonl

Use the preferred Ghidra entry VA. Stack words start at ESP+4. They are
observations, not inferred parameters. EAX need not be a return value.
The spawned process is stopped after the requested completed calls or timeout.
Exit status 1 means incomplete capture. Use a disposable copy for --exe
if the game's ordinary settings writes would be undesirable.
"""

import argparse
import hashlib
import json
from pathlib import Path
import sys
import threading


AGENT = """
const {va, hits, stack} = OPTIONS;
const mod = Process.mainModule;
const target = mod.base.add(va - 0x400000);
if (Process.arch !== "ia32" || !Process.findRangeByAddress(target)?.protection.includes("x"))
    throw Error("expected an executable x86 entry");
let seq = 0;
let completed = 0;
Interceptor.attach(target, {
    onEnter(args) {
        const {ecx, edx, esp} = this.context;
        const words = [];
        for (let i = 1; i <= stack; ++i) {
            try { words.push(esp.add(4 * i).readPointer().toString()); }
            catch (_) { words.push(null); }
        }
        this.record = {va: ptr(va).toString(), seq: ++seq, thread: this.threadId,
            caller: this.returnAddress.toString(), ecx: ecx.toString(),
            edx: edx.toString(), stack: words};
    },
    onLeave(retval) {
        if (completed >= hits) return;
        ++completed;
        send({...this.record, eax: retval.toString(), edxOut: this.context.edx.toString()});
    }
});
Interceptor.flush();
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("va", type=lambda s: int(s, 16))
    parser.add_argument("--exe", type=Path, default=Path(__file__).resolve().parents[2] / "orig/bulanci.exe")
    parser.add_argument("--hits", type=int, default=1)
    parser.add_argument("--stack", type=int, default=0)
    parser.add_argument("--timeout", type=float, default=30)
    args = parser.parse_args()
    if not 0x401000 <= args.va < 0x47EEA5:
        parser.error("supply a hex function VA in the retail .text section")
    if args.hits < 1 or args.timeout <= 0 or not 0 <= args.stack <= 32:
        parser.error("hits and timeout must be positive, stack must be 0..32")
    exe = args.exe.resolve()
    digest = hashlib.sha256(exe.read_bytes()).hexdigest()
    if digest != "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39":
        parser.error("executable differs from the reference release")

    import frida

    done = threading.Event()
    count = 0

    def message(event, data):
        nonlocal count
        if event["type"] != "send":
            print(event.get("stack", event), file=sys.stderr)
            done.set()
            return
        print(json.dumps(event["payload"]), flush=True)
        count += 1
        if count == args.hits:
            done.set()

    options = dict(va=args.va, hits=args.hits, stack=args.stack)
    pid = frida.spawn([str(exe)], cwd=str(exe.parent))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *unused: done.set())
        script = session.create_script(AGENT.replace("OPTIONS", json.dumps(options)))
        script.on("message", message)
        script.load()
        if not done.is_set():
            frida.resume(pid)
            done.wait(args.timeout)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass
    if count != args.hits:
        print(f"Captured {count}/{args.hits} completed calls", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
