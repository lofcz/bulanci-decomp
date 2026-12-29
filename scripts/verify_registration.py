"""Replay Bulanci registration and normal exit with Unicorn 2 and VC8.

Install unicorn==2.1.4 and run python scripts/verify_registration.py [--live].
Use startup.txt and VC8 .CRT$XCU relocations for the rebuilt sequence.
The original executable independently supplies the reference sequence.
Factory calls stop at dispatch, before allocation or device initialization.
"""
import argparse
import hashlib
import struct
from pathlib import Path

from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP

import check_matches as matches
from check_startup import ORDER
from eh.coff import parse
from verify_crt import PEReader, leaf, load_records, require


def pack(*values):
    return struct.pack(f"<{len(values)}I", *values)


def startup(pe):
    crt = next(r["bindings"] for r in load_records() if r["symbol"] == "__cinit")
    start, end, atexit = (matches.number(crt[k]) for k in ("___xc_a", "___xc_z", "_atexit"))
    require(pe(start, 4) == pe(end, 4) == pack(0), "invalid CRT boundaries")
    slots = [value for value, in struct.iter_unpack("<I", pe(start + 4, end - start - 4))]
    require(len(slots) == len(set(slots)) == 259 and all(slots), "unexpected CRT array")
    return slots, atexit


def rebuild(entries, needed, slots, jobs, order):
    missing = needed - entries.keys()
    require(not missing, "missing submissions " + ", ".join(map(hex, sorted(missing))))
    objects = {}
    selected = {a: entries[a] for a in needed}
    cache = matches.UnitCache()
    errors = matches.verify(selected, jobs, cache=cache, objects=objects)
    if errors and set(errors.values()) == {"source changed during build"}:
        # A concurrent edit invalidates all units depending on that header.
        errors = matches.verify(selected, jobs, cache=cache, objects=objects)
    require(not errors, ", ".join(f"{a:#x} {msg}" for a, msg in errors.items()))
    symbols = {(entries[a]["source"], entries[a]["symbol"]): a for a in slots}
    actual = []
    for name in order.read_text().splitlines():
        source = "src/bulanci/" + Path(name).with_suffix(".cpp").name
        require(source in objects, f"unknown startup object {name}")
        for section in parse(objects[source]).sections.values():
            if section.name != ".CRT$XCU":
                continue
            require(len(section.data) == 4 * len(section.relocations), source)
            for i, reloc in enumerate(section.relocations):
                require((reloc.offset, reloc.type, reloc.addend) == (4 * i, 6, 0), source)
                actual.append(symbols[source, reloc.symbol.name])
    require(sorted(actual) == sorted(slots), "missing or duplicate VC8 initializer")
    sections = {a: leaf.function(objects[r["source"]], a, r["symbol"], r["bindings"])[1]
                for a, r in selected.items()}
    return sections, actual


def replay(pe, slots, atexit, getters, overlay):
    cpu = Uc(UC_ARCH_X86, UC_MODE_32)
    cpu.mem_map(0, 4096)  # x86 exception chain
    cpu.mem_map(0x400000, 0x100000)
    cpu.mem_map(0x600000, 0x200000)
    for start, end, offset, _ in pe.sections:
        cpu.mem_write(start, pe.data[offset:offset + end - start])
    for address, code in overlay.items():
        cpu.mem_write(address, code)

    def word(address):
        return int.from_bytes(cpu.mem_read(address, 4), "little")

    def call(address, *args, this=0):
        stack, stop = 0x7ff000, 0x7ffff0
        cpu.mem_write(stack, pack(stop, *args))
        cpu.reg_write(UC_X86_REG_ESP, stack)
        cpu.reg_write(UC_X86_REG_ECX, this)
        cpu.emu_start(address, stop, count=50000)
        require(cpu.reg_read(UC_X86_REG_EIP) == stop, f"incomplete call {address:#x}")
        return cpu.reg_read(UC_X86_REG_EAX)

    def snapshot():
        return hashlib.sha256(cpu.mem_read(0x4ae000, 0xa600)).digest()

    exits, locks, factories = [], [], []
    init_lock, delete_lock = 0x600000, 0x600010
    cpu.mem_write(0x47f1a4, pack(delete_lock, init_lock))

    def boundary(uc, address, size, data):
        sp = uc.reg_read(UC_X86_REG_ESP)
        if address == atexit:
            exits.append(word(sp + 4))
        elif address in (init_lock, delete_lock):
            locks.append((address, word(sp + 4)))
        else:
            factories.append(address)
        uc.reg_write(UC_X86_REG_EAX, 0)
        uc.reg_write(UC_X86_REG_ESP, sp + (8 if address in (init_lock, delete_lock) else 4))
        uc.reg_write(UC_X86_REG_EIP, word(sp))

    def intercept(address):
        cpu.hook_add(UC_HOOK_CODE, boundary, begin=address, end=address)

    for address in (atexit, init_lock, delete_lock):
        intercept(address)
    # A nonzero initial lookup detects failure to clear the first class's cache.
    cache = 0x4b3be0
    cpu.mem_write(cache, b"\xa5" * 16384)
    trace = []
    for i, address in enumerate(slots):
        call(address)
        require(len(exits) == i + 1, f"exit registration at {address:#x}")
        trace.append((address, exits[-1], snapshot()))
    require(not any(cpu.mem_read(cache, 16384)), "class cache not cleared")

    def chain(head, offset=0):
        seen = set()
        while head:
            require(head not in seen, f"list cycle at {head:#x}")
            seen.add(head)
            yield head
            head = word(head + offset)

    interfaces = {node: word(node + 4) for node in chain(word(0x4b7be0))}
    classes = list(chain(word(0x4b7be4)))
    links = {node for cls in classes for node in chain(word(cls + 16), 8)}
    require(len(classes) == len({word(c + 8) for c in classes}) == 130, "class list")
    require(len(interfaces) == len(set(interfaces.values())) == 19, "interface list")
    require(len(links) == 102 and all(word(n) in interfaces for n in links), "class links")
    needed = set(slots + exits) | {word(n + 4) for n in links}
    needed.update((0x42e8f0, 0x42e910, 0x42e980, 0x42e9a0, 0x42ea20, 0x42ef00))

    # Execute each getter to identify its descriptor. The first virtual slot
    # dispatches this getter, so TryCast can walk the real inherited links.
    obj = 0x620000
    casts = {}
    needed.update(getters)
    class_getters = {call(fn, this=obj): fn for fn in getters}
    require(len(class_getters) == len(getters) and set(class_getters) == set(classes),
            "class getters differ from the startup list")
    rdata = pe(0x47f000, 0x2e6cc)
    for cls, getter in class_getters.items():
        vtable = 0x47f000 + rdata.index(pack(getter))
        cpu.mem_write(obj, pack(vtable))
        targets = {}
        for ancestor in chain(cls, 4):
            require(ancestor in classes, f"unknown base {ancestor:#x}")
            for link in chain(word(ancestor + 16), 8):
                targets.setdefault(word(link), word(link + 4))
        for descriptor, iid in interfaces.items():
            result = call(0x42e9a0, iid, this=obj)
            expected = call(targets[descriptor], obj) if descriptor in targets else 0
            require(result == expected, f"class {cls:#x}, interface {iid}")
            casts[cls, iid] = result

    for factory in {word(c + 12) for c in classes} - {0}:
        intercept(factory)
    for indexed in (False, True):
        for cls in classes:
            cid, factory = word(cls + 8), word(cls + 12)
            if indexed:
                call(0x42ea20, cls)
                require(word(cache + 4 * cid) == cls, f"lookup {cid}")
            if factory:
                before = len(factories)
                call(0x42ef00, cid)
                require(factories[before:] == [factory], f"factory {cid}")
    shutdown = []
    for address in reversed(exits):
        call(address)
        shutdown.append((address, snapshot()))
    require(locks == [(init_lock, 0x4b8388), (delete_lock, 0x4b8388)], "audio lock lifetime")
    return needed, trace, casts, factories, shutdown


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true")
    parser.add_argument("--order", type=Path, default=ORDER)
    parser.add_argument("-j", type=int, default=4)
    args = parser.parse_args()
    pe = PEReader(leaf.reference_image())
    slots, atexit = startup(pe)
    entries = matches.submissions(args.live)
    getters = [a for a, r in entries.items() if r["symbol"].startswith("?GetObjectClassTable@")]
    reference = replay(pe, slots, atexit, getters, {})
    sections, sequence = rebuild(entries, reference[0], slots, args.j, args.order)
    actual = replay(pe, sequence, atexit, getters, sections)
    for name, old, new in zip(("callbacks", "startup", "casts", "factories", "shutdown"), reference, actual):
        require(old == new, f"{name} mismatch")
        print(name, len(new))
    # Swapping adjacent CPoem links leaves every cast valid but reverses traversal.
    swapped = sequence.copy()
    i, j = swapped.index(0x47b380), swapped.index(0x47b3b0)
    swapped[i], swapped[j] = swapped[j], swapped[i]
    changed = replay(pe, swapped, atexit, getters, sections)
    require(changed[2] == actual[2] and changed[1][-1][2] != actual[1][-1][2]
            and [a for a, _ in changed[4]] != [a for a, _ in actual[4]],
            "registration order control failed")
    print("Swapped links changed registration and shutdown order as expected.")


if __name__ == "__main__":
    main()
