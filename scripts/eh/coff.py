"""Read VC8 i386 COFF objects. Indices are the original COFF table indices."""
from dataclasses import dataclass, field
from struct import unpack_from


@dataclass(frozen=True)
class Symbol:
    index: int
    name: str
    section: int
    value: int
    type: int
    storage: int
    aux: tuple[bytes, ...]


@dataclass(frozen=True)
class Relocation:
    offset: int
    symbol_index: int
    symbol: Symbol
    type: int
    addend: int


@dataclass
class Section:
    index: int
    name: str
    data: bytes
    flags: int
    size: int
    relocations: list[Relocation] = field(default_factory=list)
    symbols: list[Symbol] = field(default_factory=list)
    selection: int = 0
    associative: int = 0
    checksum: int = 0

    @property
    def comdat(self):
        return bool(self.flags & 0x1000)

    def function_symbols(self):
        return sorted((s.value, s.name) for s in self.symbols
                      if s.type == 0x20 and not s.name.startswith("__catch$"))


@dataclass
class Coff:
    sections: dict[int, Section]
    symbols: dict[int, Symbol]

    def find(self, name):
        return [s for s in self.symbols.values() if s.name == name]

    def symbol(self, name):
        matches = self.find(name)
        if len(matches) != 1:
            raise ValueError(f"{name!r} has {len(matches)} COFF symbols")
        return matches[0]


class MetadataDefinitions:
    """Detect incompatible copies of a named COMDAT across compiled units."""

    def __init__(self, *prefixes):
        self.prefixes = prefixes
        self.signatures = {}
        self.conflicts = set()

    @staticmethod
    def _edge(rel):
        target = rel.symbol
        # A virtual method may be defined locally or by another unit. For
        # data edges, an external declaration and a local definition have
        # different roles, but positive section numbers are TU-specific.
        section = min(target.section, 1) if not target.type else None
        return (rel.offset, rel.type, target.name, target.type, target.storage, target.value, section)

    def collect(self, coff):
        for sym in coff.symbols.values():
            if sym.section <= 0 or not sym.name.startswith(self.prefixes):
                continue
            sec = coff.sections[sym.section]
            # Compare decorated relocation targets, never TU-local indices.
            signature = (
                sec.name, sec.selection, sec.flags, sym.value, sym.type, sym.storage, sec.data,
                tuple(sorted(self._edge(r) for r in sec.relocations)),
            )
            if self.signatures.setdefault(sym.name, signature) != signature:
                self.conflicts.add(sym.name)


def parse(obj: bytes) -> Coff:
    """Parse metadata only. Uninitialized sections have empty data and a size."""
    def require(start, length, what):
        if start < 0 or start + length > len(obj):
            raise ValueError(f"truncated {what} at {start:#x}")

    require(0, 20, "COFF header")
    machine, count, table, nsyms, optional = unpack_from("<HH4xIIH", obj)
    if machine != 0x14c or optional:
        raise ValueError("expected an i386 COFF object")
    require(20, count * 40, "section headers")
    strings = table + nsyms * 18
    string_size = 0
    if table:
        if table < 20 + count * 40:
            raise ValueError("symbol table overlaps section headers")
        require(table, nsyms * 18 + 4, "symbol table")
        string_size, = unpack_from("<I", obj, strings)
        if string_size < 4:
            raise ValueError("invalid string table size")
        require(strings, string_size, "string table")
    elif nsyms:
        raise ValueError("missing symbol table")

    def long_name(offset):
        if not 4 <= offset < string_size:
            raise ValueError(f"invalid string offset {offset}")
        start = strings + offset
        end = obj.find(b"\0", start, strings + string_size)
        if end < 0:
            raise ValueError("unterminated COFF name")
        return obj[start:end].decode("latin1")

    def payload(start, length, what):
        require(start, length, what)
        if start < 20 + count * 40 or (table and start + length > table):
            raise ValueError(f"{what} overlaps COFF tables")

    sections = {}
    reloc_tables = {}
    for i in range(1, count + 1):
        raw, size, ptr, rel, nrel, flags = unpack_from(
            "<8s8xIII4xH2xI", obj, 20 + 40 * (i - 1))
        raw = raw.rstrip(b"\0")
        if raw.startswith(b"/") and not raw[1:].isdigit():
            raise ValueError(f"invalid section name offset {raw!r}")
        name = long_name(int(raw[1:])) if raw.startswith(b"/") else raw.decode("latin1")
        if ptr:
            payload(ptr, size, name)
        elif size and not flags & 0x80:
            raise ValueError(f"missing raw data for {name}")
        data = bytes(obj[ptr:ptr + size]) if ptr else b""
        sections[i] = Section(i, name, data, flags, size)
        if nrel and not rel:
            raise ValueError(f"missing relocation table for {name}")
        if flags & 0x01000000:
            payload(rel, 10, "relocation count")
            total, reserved, kind = unpack_from("<IIH", obj, rel)
            if nrel != 0xffff or total <= 0xffff or reserved or kind:
                raise ValueError("invalid relocation overflow count")
            rel, nrel = rel + 10, total - 1
        if nrel:
            payload(rel, 10 * nrel, "relocation table")
            reloc_tables[i] = range(rel, rel + nrel * 10, 10)

    symbols = {}
    i = 0
    while i < nsyms:
        pos = table + i * 18
        raw, value, sec, typ, storage, naux = unpack_from("<8sIhHBB", obj, pos)
        if i + naux >= nsyms or not -2 <= sec <= count:
            raise ValueError(f"invalid aux count or section for symbol {i}")
        name = (long_name(int.from_bytes(raw[4:], "little")) if raw[:4] == bytes(4)
                else raw.rstrip(b"\0").decode("latin1"))
        aux = tuple(bytes(obj[j:j + 18]) for j in range(pos + 18, pos + 18 * (1 + naux), 18))
        sym = Symbol(i, name, sec, value, typ, storage, aux)
        symbols[i] = sym
        if sec > 0:
            section = sections[sec]
            section.symbols.append(sym)
            if storage == 3 and not typ and not value and aux and name == section.name:
                length, nrel, checksum, parent, selection = unpack_from("<IH2xIHB", aux[0])
                expected = min(len(reloc_tables.get(sec, ())), 0xffff)
                if length != section.size or nrel != expected:
                    raise ValueError(f"inconsistent section auxiliary record for {sec}")
                if selection > 7 or bool(selection) != section.comdat:
                    raise ValueError(f"invalid COMDAT selection for {sec}")
                section.checksum = checksum
                section.selection = selection
                if selection == 5:
                    if parent not in sections or parent == sec or not sections[parent].comdat:
                        raise ValueError(f"invalid associative COMDAT parent {parent}")
                    section.associative = parent
        i += naux + 1

    # SECTION uses a 16-bit index. DIR32, DIR32NB, SECREL and REL32 use dwords.
    widths = {0: 0, 1: 2, 2: 2, 6: 4, 7: 4, 10: 2, 11: 4, 13: 1, 20: 4}
    for sec, positions in reloc_tables.items():
        section = sections[sec]
        for pos in positions:
            off, idx, kind = unpack_from("<IIH", obj, pos)
            if idx not in symbols:
                raise ValueError(f"bad relocation symbol {idx} in section {sec}")
            if kind not in widths:
                raise ValueError(f"unsupported i386 relocation {kind:#x}")
            end = off + widths[kind]
            if end > len(section.data):
                raise ValueError(f"relocation outside section {sec} at {off:#x}")
            addend = int.from_bytes(section.data[off:end], "little")
            section.relocations.append(Relocation(off, idx, symbols[idx], kind, addend))
    return Coff(sections, symbols)
