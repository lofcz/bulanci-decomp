"""Main-thread hardware access samples for the private Wine game in field_trace.py."""

from collections import Counter
import ctypes
import fcntl
import json
import mmap
import os
from pathlib import Path
import platform
import struct
import time

PERF_EVENT_OPEN_X86_64 = 298
PERF_TYPE_BREAKPOINT = 5
PERF_SAMPLE_IP = 1
PERF_FORMAT_TOTAL_TIME_ENABLED = 1
PERF_FORMAT_TOTAL_TIME_RUNNING = 2
PERF_PINNED = 1 << 2
PERF_EXCLUDE_KERNEL = 1 << 5
PERF_EXCLUDE_HV = 1 << 6
PERF_FLAG_FD_CLOEXEC = 1 << 3
HW_BREAKPOINT_RW = 3
PERF_EVENT_IOC_DISABLE = 0x2401
PERF_RECORD_LOST = 2
PERF_RECORD_SAMPLE = 9
METADATA_HEAD = 1024
ATTR = struct.Struct("=IIQQQQQIIQQ")
HEADER = struct.Struct("=IHH")
U64 = struct.Struct("=Q")


def game_thread(work):
    game = work / "bulanci.exe"
    matches = []
    for path in Path("/proc").glob("[0-9]*"):
        try:
            if (path / "cwd").samefile(work) and str(game) in (path / "maps").read_text():
                matches.append(int(path.name))
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            pass
    if len(matches) != 1:
        raise RuntimeError(f"expected exactly one private Wine game, found {matches}")
    return matches[0]


def drain(ring, hits):
    head, tail, start, size = struct.unpack_from("=4Q", ring, METADATA_HEAD)
    if not size or not 0 <= head - tail <= size:
        raise RuntimeError("invalid or overrun perf ring")
    while tail < head:
        kind, _, length = HEADER.unpack_from(ring, start + tail % size)
        if length < HEADER.size or length % 8 or tail + length > head:
            raise RuntimeError("truncated perf record")
        if kind == PERF_RECORD_LOST:
            raise RuntimeError("lost hardware watch samples")
        if kind == PERF_RECORD_SAMPLE:
            if length != HEADER.size + U64.size:
                raise RuntimeError("unexpected perf sample layout")
            ip, = U64.unpack_from(ring, start + (tail + HEADER.size) % size)
            hits[hex(ip)] += 1
        tail += length
    U64.pack_into(ring, METADATA_HEAD + 8, tail)


class Watch:
    def __init__(self, tid, address, width):
        if width not in (1, 2, 4) or address % width or not 0 < address < 1 << 32:
            raise ValueError(f"bad field address {address:#x} or width {width}")
        attr = ATTR.pack(PERF_TYPE_BREAKPOINT, ATTR.size, 0, 1, PERF_SAMPLE_IP,
                         PERF_FORMAT_TOTAL_TIME_ENABLED | PERF_FORMAT_TOTAL_TIME_RUNNING,
                         PERF_PINNED | PERF_EXCLUDE_KERNEL | PERF_EXCLUDE_HV, 1,
                         HW_BREAKPOINT_RW, address, width)
        self.hits = Counter()
        self.fd = ctypes.CDLL(None, use_errno=True).syscall(
            PERF_EVENT_OPEN_X86_64, attr, tid, -1, -1, PERF_FLAG_FD_CLOEXEC)
        if self.fd < 0:
            error = ctypes.get_errno()
            raise OSError(error, f"perf_event_open for the local Wine game: {os.strerror(error)}")
        try:
            self.ring = mmap.mmap(self.fd, 17 * mmap.PAGESIZE)
        except BaseException:
            os.close(self.fd)
            raise

    def close(self):
        self.ring.close()
        os.close(self.fd)

    def finish(self):
        fcntl.ioctl(self.fd, PERF_EVENT_IOC_DISABLE, 0)
        drain(self.ring, self.hits)
        sample = os.read(self.fd, 24)
        if len(sample) != 24:
            raise RuntimeError("hardware watchpoint could not be scheduled")
        count, enabled, running = struct.unpack("=3Q", sample)
        if not running or running != enabled or count != sum(self.hits.values()):
            raise RuntimeError(f"incomplete watch: {sum(self.hits.values())}/{count} "
                               f"samples, {running}/{enabled} ns")
        return dict(count=count, nextPC=dict(self.hits))


def observe(proc, work, timeout=150):
    if (platform.system(), platform.machine()) != ("Linux", "x86_64"):
        raise RuntimeError("field tracing requires x86-64 Linux")
    deadline = time.monotonic() + timeout
    tid, active, records = None, {}, []
    step = 1
    try:
        while proc.poll() is None:
            if time.monotonic() > deadline:
                raise TimeoutError("game field trace timed out")
            for watch in active.values():
                drain(watch.ring, watch.hits)
            request = work / f"watch-{step}.json"
            if not request.exists():
                time.sleep(0.01)
                continue
            try:
                event = json.loads(request.read_text())
            except json.JSONDecodeError:
                continue
            if tid is None:
                tid = game_thread(work)
            if event["fields"]:
                if active or len(event["fields"]) > 4:
                    raise RuntimeError("overlapping hardware watch groups")
                records.append(dict(name=event["name"], begin=event["body"]))
                for name, address, width in event["fields"]:
                    if name in active:
                        raise ValueError(f"duplicate field {name}")
                    active[name] = Watch(tid, int(address, 0), width)
            else:
                if not active or event["name"] != records[-1]["name"]:
                    raise ValueError("unbalanced field lifetime")
                records[-1].update(end=event["body"], fields={
                    name: watch.finish() for name, watch in active.items()})
                for watch in active.values():
                    watch.close()
                active.clear()
            (work / f"armed-{step}").write_text("ok")
            step += 1
        if proc.returncode or active or not records:
            raise RuntimeError(f"incomplete game trace, exit {proc.returncode}, active {list(active)}")
        return records
    finally:
        for watch in active.values():
            watch.close()
