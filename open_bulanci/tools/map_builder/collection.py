import argparse
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from build import readable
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


def details(level):
    events = level.get("interactions", {})
    portals = events.get("portals", [])
    return dict(id=level["id"], title=level["name"],
                triggers=sum(bool(p["exits"]) for p in portals),
                destinations=sum(not p["exits"] for p in portals),
                exits=sum(len(p["exits"]) for p in portals), mines=len(events.get("mines", [])),
                vampires=(events.get("vampires") or {}).get("limit", 0),
                opponents=events.get("opponents", []),
                disabled=len(level.get("disabled_eap_obstacles", [])),
                solids=len(level["solids"]), sprites=len(level.get("cutouts", [])),
                starts=sum(map(len, level["spawns"])), drops=len(level["drops"]))


def export_level(task):
    index, scene, folder = task
    try:
        arena = Community(index, scene.slug, scene.stage)
        level = arena.source()
        save_source(level, scene.stage, folder)
        return dict(slug=scene.slug, files=scene.files, sha256=scene.sha256,
                    key=scene.key, same_scene_as=scene.same_scene_as, scale=arena.scale,
                    **details(level))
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
    write_index(output, result)


def copy_volume(source, folder, defaults):
    if folder.resolve().is_relative_to(source.resolve()):
        raise ValueError(f"Choose an output directory outside {source}")
    shutil.copytree(source, folder, ignore=shutil.ignore_patterns(".*", "*.pack", "__pycache__"))
    levels = {}
    for path in sorted((folder / "maps").glob("*.json")):
        level = json.loads(path.read_text(encoding="utf-8"))
        if level["slug"] != path.stem:
            raise ValueError(f"Map slug must match {path.name}")
        if "surfaces" in level:
            rows = level.pop("surfaces")
            overrides = [row for row in rows if row not in defaults]
            if overrides:
                level["surfaces"] = overrides
            if not rows or len(overrides) != len(rows):
                path.write_text(readable(level), encoding="utf-8", newline="\n")
        levels[level["slug"]] = details(level)
    return levels


def repack(source, output, packer, defaults):
    volumes = json.loads((source / "index.json").read_text(encoding="utf-8"))
    if not volumes:
        raise ValueError(f"No volumes in {source}")
    for i, volume in enumerate(volumes, 1):
        name = f"volume-{i:02}"
        if volume["pack"] != f"{name}.pack":
            raise ValueError(f"Expected {name}.pack in the collection index")
        entries = volume["maps"]
        print(f"{name}  Repacking {len(entries)} maps", flush=True)
        folder = output / name
        stats = copy_volume(source / name, folder, defaults)
        if sorted(stats) != sorted(entry["slug"] for entry in entries):
            raise ValueError(f"Map slugs in {name} no longer match the source index")
        for entry in entries:
            entry.update(stats[entry["slug"]])
        entries.sort(key=lambda entry: entry["id"])
        volume.update(pack_and_check(packer, folder))
        print(f'{volume["pack"]}  {volume["bytes"]:,} bytes verified', flush=True)
    write_index(output, volumes)


def write_index(output, volumes):
    (output / "index.json").write_text(json.dumps(volumes, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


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
    parser.add_argument("inputs", nargs="*", type=Path)
    parser.add_argument("--repack", type=Path, help="rebuild an editable collection without converting EAP files")
    parser.add_argument("--inherit-from", type=Path, help="old surfaces.json to compare when converting material overrides")
    parser.add_argument("--data", type=Path, default=ROOT.parent / "orig/bulanci.exe")
    parser.add_argument("--bin-dir", type=Path, required=True, help="directory with arena_pack and, for new EAP imports, examples/eap_art")
    parser.add_argument("--out", type=Path, required=True, help="new directory for verified packs and sources")
    parser.add_argument("--work", type=Path, help="cache decoded layouts and reference frames")
    parser.add_argument("--workers", type=int, default=3)
    parser.add_argument("--maps-per-pack", type=int, default=160)
    args = parser.parse_args()
    if bool(args.inputs) == bool(args.repack):
        parser.error("provide EAP inputs or --repack with an existing collection")
    if args.inherit_from and not args.repack:
        parser.error("--inherit-from requires --repack")
    if args.workers < 1 or not 1 <= args.maps_per_pack <= 255:
        parser.error("use at least one worker and 1 to 255 maps per pack")
    if args.out.exists():
        parser.error("choose a new output directory to preserve edited sources")
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=args.out.parent) as temp:
        if args.repack:
            path = args.inherit_from or ROOT / "content/materials/surfaces.json"
            defaults = json.loads(path.read_text(encoding="utf-8"))
            output = Path(temp) / "collection"
            output.mkdir()
            repack(args.repack, output, executable(args.bin_dir, "arena_pack"), defaults)
            output.rename(args.out)
        else:
            assemble(args, args.work or Path(temp))


if __name__ == "__main__":
    main()
