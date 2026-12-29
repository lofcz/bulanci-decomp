"""Extract complete VC8 /GR vftables from one i386 COFF object."""

from dataclasses import dataclass
from struct import unpack_from

from .coff import Coff, Section, Symbol


@dataclass(frozen=True)
class Slot:
    offset: int  # Relative to the vftable symbol, excluding the locator.
    target: str
    symbol_index: int
    fallback: str | None


@dataclass(frozen=True)
class VTable:
    name: str
    section: int
    offset: int  # Symbol offset inside its COMDAT.
    size: int  # Complete section size including locator.
    locator: str
    object_offset: int  # Offset of the vfptr in the complete object.
    slots: tuple[Slot, ...]


def _section(coff: Coff, sym: Symbol, name: str, selection: int) -> Section:
    sec = coff.sections.get(sym.section)
    if (
        sym.storage != 2
        or sym.type != 0
        or sec is None
        or sec.name != name
        or not sec.comdat
        or sec.selection != selection
        or sec.flags & 0xA0000000
        or sec.flags & 0x40000040 != 0x40000040
        or sec.size != len(sec.data)
        or [s for s in sec.symbols if s.storage == 2] != [sym]
    ):
        raise ValueError(f"{sym.name}: invalid read-only {name} COMDAT")
    return sec


def _pointers(coff: Coff, section: Section, offsets: range) -> list[Symbol]:
    refs = sorted(section.relocations, key=lambda r: r.offset)
    if [r.offset for r in refs] != list(offsets):
        raise ValueError(f"section {section.index}: incomplete or overlapping relocations")
    for r in refs:
        if (
            r.type != 6
            or r.addend
            or any(section.data[r.offset : r.offset + 4])
            or coff.symbols.get(r.symbol_index) != r.symbol
        ):
            raise ValueError(f"section {section.index}+{r.offset:#x}: expected direct DIR32 symbol")
    return [r.symbol for r in refs]


def _locator(coff: Coff, table: Symbol, locator: Symbol) -> int:
    if locator.name != "??_R4" + table.name[4:] or locator.value != 0:
        raise ValueError(f"{table.name}: incorrect complete object locator")
    col = _section(coff, locator, ".rdata$r", 2)
    if col.size != 20:
        raise ValueError(f"{locator.name}: incorrect locator size")
    signature, offset, displacement = unpack_from("<III", col.data)
    if signature or displacement:
        raise ValueError(f"{locator.name}: unsupported locator signature or displacement")
    desc, hierarchy = _pointers(coff, col, range(12, 20, 4))
    if (
        not desc.name.startswith("??_R0")
        or not hierarchy.name.startswith("??_R3")
        or desc.section <= 0
        or hierarchy.section <= 0
    ):
        raise ValueError(f"{locator.name}: missing type descriptor or hierarchy")
    return offset


def _function(coff: Coff, target: Symbol) -> None:
    if (
        target.type != 0x20
        or target.storage not in (2, 105)
        or target.section < 0
        or (target.section == 0 and target.value != 0)
    ):
        raise ValueError(f"{target.name}: expected a function symbol")
    if target.section:
        code = coff.sections.get(target.section)
        if code is None or not code.flags & 0x20 or target.value >= code.size:
            raise ValueError(f"{target.name}: target outside code")


def _slot(coff: Coff, offset: int, target: Symbol) -> Slot:
    _function(coff, target)
    fallback = None
    if target.storage == 105:  # Weak external. Preserve the reference and its default separately.
        if target.section or len(target.aux) != 1 or len(target.aux[0]) != 18:
            raise ValueError(f"{target.name}: invalid weak external")
        index, search = unpack_from("<II", target.aux[0])
        default = coff.symbols.get(index)
        if search not in (1, 2, 3) or default is None or default.storage != 2:
            raise ValueError(f"{target.name}: invalid weak default")
        _function(coff, default)
        fallback = default.name
    return Slot(offset, target.name, target.index, fallback)


def extract(coff: Coff) -> list[VTable]:
    """Return definitions in COFF symbol order. Reject malformed or incomplete tables."""
    tables = []
    seen = set()
    for sym in coff.symbols.values():
        if not sym.name.startswith("??_7") or sym.section == 0:
            continue
        if sym.name in seen:
            raise ValueError(f"{sym.name}: duplicate definition")
        seen.add(sym.name)
        sec = _section(coff, sym, ".rdata", 6)
        if sym.value != 4 or sec.size < 8 or sec.size % 4:
            raise ValueError(f"{sym.name}: invalid vftable size or offset")
        locator, *entries = _pointers(coff, sec, range(0, sec.size, 4))
        object_offset = _locator(coff, sym, locator)
        slots = tuple(_slot(coff, i * 4, target) for i, target in enumerate(entries))
        tables.append(
            VTable(sym.name, sec.index, sym.value, sec.size, locator.name, object_offset, slots)
        )
    return tables
