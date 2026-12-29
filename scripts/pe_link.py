"""Fixed-layout PE32 link from VC8 COFF, the SDK and the game's resources.

The linker builds a new image. Its inputs contain section placements and
symbol addresses, never an old code image or a list of byte differences.
"""
import struct
from typing import NamedTuple

import check_matches
from eh import handlers
import pe_coff
import pe_eh
import pe_globals
import pe_header as pe
import pe_initializers
import pe_resources
import pe_rtti
import pe_sdk
import verify_crt


class Contribution(NamedTuple):
    va: int
    data: bytes
    group: str
    name: str


def safe_seh(records):
    """VC8 strips .sxdata after collecting the selected handlers in RVA order."""
    config, = [r for r in records if r["symbol"] == "__load_config_used"]
    table = verify_crt.address(config["bindings"]["___safe_se_handler_table"])
    count = verify_crt.address(config["bindings"]["___safe_se_handler_count"])
    targets = handlers.archive_registrations(records)
    # Each live C++ handler belongs to the code COMDAT selected by its parent.
    # pe_eh validates its .sxdata entry and the label offset inside .text$x.
    for row in check_matches.submissions().values():
        name = pe_eh.HANDLER + row["symbol"]
        if name in row["bindings"]:
            targets.add(row["bindings"][name])
    if len(targets) != count:
        raise ValueError(f"SafeSEH has {len(targets)} registrations, expected {count}")
    offsets = [va - pe.IMAGE_BASE for va in sorted(targets)]
    if not all(pe.TEXT.rva <= n < pe.TEXT.rva + pe.TEXT.size for n in offsets):
        raise ValueError("SafeSEH entry outside .text")
    return Contribution(table, struct.pack(f"<{count}I", *offsets), "seh", "SafeSEH table")


def inputs(objects):
    """Collect all selected code and data before checking layout and alignment."""
    for group, generate in (
        ("source", pe_coff.functions), ("eh", pe_eh.contributions),
        ("rtti", pe_rtti.contributions), ("globals", pe_globals.contributions),
        ("initializers", pe_initializers.contributions),
    ):
        for va, data, name in generate(objects):
            yield Contribution(va, data, group, name)
    for va, data, name in pe_sdk.contributions():
        yield Contribution(va, data, "sdk", name)
    imports = {item["slot"]: name.removeprefix("_").split("@")[0]
               for name, item in pe_sdk.import_tables().symbols.items()}
    records = verify_crt.load_records()
    for va, data, _, row in verify_crt.linked_sections(records=records, imports=imports):
        yield Contribution(va, data, "crt", row["member"] + " " + row["symbol"])
    yield safe_seh(records)


def place(image, contributions):
    """Consume ordered, non-overlapping spans. Only inter-function gaps get INT3."""
    cursor = pe.IMAGE_BASE + pe.TEXT.rva
    text_end = cursor + pe.TEXT.size
    for va, data, _, name in contributions:
        if not data or va < cursor:
            raise ValueError(f"empty or overlapping input {name} at {va:#x}")
        end = va + len(data)
        for section in (pe.TEXT, pe.RDATA, pe.DATA):
            start = pe.IMAGE_BASE + section.rva
            if start <= va and end <= start + min(section.size, section.raw_size):
                break
        else:
            raise ValueError(f"input {name} outside file-backed sections at {va:#x}")
        offset = section.offset + va - start
        if cursor < text_end:
            gap = va - cursor
            if section != pe.TEXT or gap >= 16:
                raise ValueError(f"missing executable contribution at {cursor:#x}")
            image[offset - gap:offset] = b"\xcc" * gap
        image[offset:offset + len(data)] = data
        cursor = end
    if cursor < text_end:
        raise ValueError(f"incomplete .text at {cursor:#x}")


def link(objects, engine, resources):
    """Return the checksummed, unpacked PE and a map of its COFF contributions."""
    contributions = sorted(inputs(objects), key=lambda item: item.va)
    image = bytearray(pe.FILE_SIZE)
    image[:pe.HEADER_SIZE] = pe.header(engine)
    place(image, contributions)
    directory = pe_resources.section(resources)
    if pe_resources.RVA != pe.RSRC.rva or len(directory) != pe.RSRC.size:
        raise ValueError("resource directory does not fit the release layout")
    image[pe.RSRC.offset:] = directory + pe_resources.padding(pe.RSRC.raw_size - len(directory))
    struct.pack_into("<I", image, pe.CHECKSUM_OFFSET, pe.checksum(image))
    return bytes(image), contributions
