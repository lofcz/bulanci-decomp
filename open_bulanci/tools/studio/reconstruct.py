import argparse
import io
from pathlib import Path
import shlex
import subprocess
import tarfile
import uuid


VIEWS = ("front", "left", "back", "right")


def prepare(art, target):
    for index, name in enumerate(VIEWS):
        x, y = 512 * (index % 2), 512 * (index // 2)
        subprocess.run([
            "magick", str(art), "-crop", f"512x512+{x}+{y}", "+repage", "-alpha", "set",
            "-channel", "alpha", "-fuzz", "9%", "-fill", "none", "-draw", "alpha 0,0 floodfill",
            "+channel", "-trim", "+repage", "-resize", "848x848", "-gravity", "center",
            "-background", "none", "-extent", "1024x1024", "-alpha", "on", "-channel",
            "rgba", "-depth", "8", "PNG32:" + str(target / f"{name}.png")
        ], check=True)


WORKER = """
import json
import os
from pathlib import Path
import shutil
import sys
import tarfile
import time
import urllib.request

key, port = sys.argv[1:]
os.environ["PORT"] = port
import mv
import pairs

source = Path("ComfyUI/input") / key
target = Path("ComfyUI/output") / key
source.mkdir()
target.mkdir()
try:
    with tarfile.open(fileobj=sys.stdin.buffer, mode="r|") as files:
        for member in files:
            if member.name not in {f"{v}.png" for v in mv.V} or not member.isfile():
                raise ValueError(member.name)
            (source / f"bulanci_rig_{member.name}").write_bytes(files.extractfile(member).read())
    graph = mv.pmv(key + "/bulanci", 42)
    mv.out(graph, ["24", 0], "90", "base")
    pairs.d3mv(graph, "detail", 42, top=1024)
    for node in graph.values():
        if node["class_type"] == "SaveGLB":
            name = Path(node["inputs"]["filename_prefix"]).name
            node["inputs"]["filename_prefix"] = key + "/" + name
    endpoint = "http://127.0.0.1:" + port + "/api/"
    def call(path, body=None):
        data = json.dumps(body).encode() if body is not None else None
        request = urllib.request.Request(endpoint + path, data=data, headers={"Content-Type": "application/json"})
        with urllib.request.urlopen(request, timeout=30) as reply:
            return json.load(reply)
    if any(call("queue").values()):
        raise RuntimeError("3D worker already busy")
    job = call("prompt", {"prompt": graph})["prompt_id"]
    print("Submitted", job, file=sys.stderr)
    deadline = time.monotonic() + 1200
    while time.monotonic() < deadline:
        record = call("history/" + job).get(job)
        if record:
            break
        time.sleep(2)
    if not record:
        raise TimeoutError(job)
    if record["status"]["status_str"] != "success":
        errors = [d["exception_message"] for k, d in record["status"]["messages"] if k == "execution_error"]
        raise RuntimeError(errors)
    with tarfile.open(fileobj=sys.stdout.buffer, mode="w|") as result:
        for name in ("base", "detail"):
            models = list(target.glob(name + "*.glb"))
            if len(models) != 1:
                raise RuntimeError("No matching mesh for " + name)
            result.add(models[0], arcname=name + ".glb")
finally:
    shutil.rmtree(source)
    shutil.rmtree(target)
"""


def reconstruct(dest, server, port):
    key = "bulanci_" + uuid.uuid4().hex
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w") as archive:
        for name in VIEWS:
            archive.add(dest / (name + ".png"), arcname=name + ".png")
    command = "cd d3v3 && venv/bin/python -B -c " + shlex.quote(WORKER) + f" {key} {port}"
    result = subprocess.run(
        ["ssh", "-o", "BatchMode=yes", "-o", "ControlPath=none", "-o", "StrictHostKeyChecking=yes", server, command],
        input=data.getvalue(), stdout=subprocess.PIPE, check=True
    )
    with tarfile.open(fileobj=io.BytesIO(result.stdout)) as archive:
        for name in ("base.glb", "detail.glb"):
            mesh = archive.extractfile(name).read()
            if mesh[:4] != b"glTF":
                raise ValueError(name)
            (dest / name).write_bytes(mesh)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("concept", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--server", default="mlserver")
    parser.add_argument("--port", type=int, default=8198)
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    prepare(args.concept, args.out)
    reconstruct(args.out, args.server, args.port)
    from shape import retopologize

    retopologize(args.out / "detail.glb").export(args.out / "cushion.glb")
