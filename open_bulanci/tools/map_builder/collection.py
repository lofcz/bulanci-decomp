import argparse
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from community import Community, ROOT, VAMPIRE_ATLAS, discover, identifier, save_source


MAX_VOLUME_ART = 224 * 1024 * 1024


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def group_files(inputs):
    groups = {}
    for path in discover(inputs, limit=None):
        groups.setdefault(digest(path), []).append(path)
    return groups


def executable(folder, name):
    for directory in (folder, folder / "examples"):
        for filename in (name, f"{name}.exe"):
            if (directory / filename).is_file():
                return (directory / filename).resolve()
    raise ValueError(f"{name} not found in {folder}")


def run(tool, *args):
    status = subprocess.run([tool, *args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if status.returncode:
        message = status.stdout.decode(errors="replace").strip()
        raise RuntimeError(f"{tool.name} failed on {args[-1]}\n{message}")


def prepare(cache, data, decoder):
    folder = cache / f"{digest(decoder)}-{digest(data)}"
    folder.mkdir(parents=True, exist_ok=True)
    return folder


def decode(cache, data, decoder, files):
    sha, paths = files
    folder = cache / sha
    stage = folder / "0"
    if not (stage / "layout.json").is_file():
        folder.mkdir(exist_ok=True)
        with TemporaryDirectory(dir=folder) as temp:
            run(decoder, data, temp, paths[0])
            (Path(temp) / "0").rename(stage)
    return stage


def texture_bytes(stage):
    return sum(f.stat().st_size for f in (stage / "ground.png", stage / "sprites.png") if f.is_file())


def picture_hash(layout, stage):
    snapshot = layout.copy()
    snapshot.pop("key")
    data = hashlib.sha256(json.dumps(snapshot, sort_keys=True).encode())
    data.update(bytes.fromhex(digest(stage / "ground.png")))
    if layout["layers"]:
        for filename in ("atlas.json", "sprites.png"):
            data.update(bytes.fromhex(digest(stage / filename)))
    return data.hexdigest()


@dataclass
class Scene:
    stage: Path
    slug: str
    files: list
    sha256: str
    key: int
    same_scene_as: str | None


def scenes_for(files, stages):
    seen = {}
    slugs = set()
    for (sha, paths), stage in zip(files.items(), stages, strict=True):
        layout = json.loads((stage / "layout.json").read_text(encoding="utf-8"))
        fingerprint = picture_hash(layout, stage)
        slug = identifier(paths[0], slugs)
        alias = seen.get(fingerprint)
        seen.setdefault(fingerprint, slug)
        yield Scene(stage, slug, [f.name for f in paths], sha, layout["key"], alias)


def volumes(scenes, maximum):
    batch = []
    size = 0
    for scene in scenes:
        extra = texture_bytes(scene.stage)
        if batch and (len(batch) == maximum or size + extra > MAX_VOLUME_ART):
            yield batch
            batch = []
            size = 0
        batch.append(scene)
        size += extra
    if batch:
        yield batch


def export_level(task):
    index, scene, folder = task
    try:
        arena = Community(index, scene.slug, scene.stage)
        level = arena.source()
        save_source(level, scene.stage, folder)
        events = level["interactions"]
        portals = events.get("portals", [])
        return dict(id=index, slug=scene.slug, title=level["name"], files=scene.files, sha256=scene.sha256,
                    key=scene.key, same_scene_as=scene.same_scene_as,
                    triggers=sum(bool(p["exits"]) for p in portals),
                    destinations=sum(not p["exits"] for p in portals),
                    exits=sum(len(p["exits"]) for p in portals), mines=len(events.get("mines", [])),
                    vampires=events.get("vampires", {}).get("limit", 0),
                    opponents=events.get("opponents", []),
                    scale=arena.scale, disabled=len(arena.disabled), solids=len(arena.solids),
                    sprites=len(arena.cutouts), starts=sum(map(len, arena.spawns)), drops=len(level["drops"]))
    except Exception as err:
        raise RuntimeError(f"Unable to convert {scene.slug} from {scene.stage}") from err


def compare_maps(first, second):
    def manifest(root):
        return {p.relative_to(root): digest(p) for p in (root / "maps").rglob("*") if p.is_file()}

    inputs = manifest(first)
    outputs = manifest(second)
    if inputs != outputs:
        path = next(p for p in inputs.keys() | outputs.keys() if inputs.get(p) != outputs.get(p))
        raise ValueError(f"{path} failed the source round trip")


def pack_and_check(packer, folder):
    pack = folder.with_suffix(".pack")
    run(packer, "--standalone", folder, pack)
    sha = digest(pack)
    with TemporaryDirectory(dir=folder.parent) as temp:
        unpacked = Path(temp) / "sources"
        rebuilt = Path(temp) / "rebuilt.pack"
        run(packer, "--export", pack, unpacked)
        compare_maps(folder, unpacked)
        run(packer, "--standalone", unpacked, rebuilt)
        if digest(rebuilt) != sha:
            raise ValueError(f"{pack.name} changed after export and rebuild")
    return dict(pack=pack.name, sha256=sha, bytes=pack.stat().st_size)


def build_collection(scenes, maximum, output, packer, workers, decoder, data):
    result = []
    with ProcessPoolExecutor(max_workers=workers) as pool:
        for index, batch in enumerate(volumes(scenes, maximum), 1):
            folder = output / f"volume-{index:02}"
            print(f"{folder.name}  Converting {len(batch)} maps", flush=True)
            tasks = [(i, scene, folder) for i, scene in enumerate(batch)]
            entries = list(pool.map(export_level, tasks))
            for entry in entries:
                if entry["disabled"]:
                    print(f'{entry["slug"]}  Disabled {entry["disabled"]} full-playfield obstacle(s)')
                if entry["scale"] > 1:
                    print(f'{entry["slug"]}  Enlarged to {entry["scale"]} times the standard scale')
            if any(entry["vampires"] for entry in entries):
                run(decoder, data, (folder / VAMPIRE_ATLAS).parent, "--vampires")
            volume = pack_and_check(packer, folder)
            volume["maps"] = entries
            result.append(volume)
            print(f'{volume["pack"]}  {volume["bytes"]:,} bytes verified', flush=True)
    (output / "index.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def assemble(args, cache):
    decoder = executable(args.bin_dir, "eap_art")
    packer = executable(args.bin_dir, "arena_pack")
    groups = group_files(args.inputs)
    print(f"{len(groups)} distinct EAP files", flush=True)
    decoded = prepare(cache, args.data, decoder)
    stages = []
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        jobs = [pool.submit(decode, decoded, args.data, decoder, item) for item in groups.items()]
        for n, job in enumerate(jobs, 1):
            stages.append(job.result())
            if n % 50 == 0 or n == len(jobs):
                print(f"Decoded {n}/{len(jobs)}", flush=True)
    scenes = list(scenes_for(groups, stages))
    with TemporaryDirectory(dir=args.out.parent) as temp:
        output = Path(temp) / "collection"
        output.mkdir()
        build_collection(scenes, args.maps_per_pack, output, packer, args.workers, decoder, args.data)
        output.rename(args.out)
    print(f"Verified {len(scenes)} editable maps under {args.out}")


def main():
    parser = argparse.ArgumentParser(description="Build and round-trip a collection of editable EAP maps")
    parser.add_argument("inputs", nargs="+", type=Path)
    parser.add_argument("--data", type=Path, default=ROOT.parent / "orig/bulanci.exe")
    parser.add_argument("--bin-dir", type=Path, required=True, help="directory with arena_pack and examples/eap_art")
    parser.add_argument("--out", type=Path, required=True, help="new directory for verified packs and sources")
    parser.add_argument("--work", type=Path, help="cache decoded layouts and reference frames")
    parser.add_argument("--workers", type=int, default=3)
    parser.add_argument("--maps-per-pack", type=int, default=160)
    args = parser.parse_args()
    if args.workers < 1 or not 1 <= args.maps_per_pack <= 255:
        parser.error("use at least one worker and 1 to 255 maps per pack")
    if args.out.exists():
        parser.error("choose a new output directory to preserve edited sources")
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=args.out.parent) as temp:
        assemble(args, args.work or Path(temp))


if __name__ == "__main__":
    main()
