"""Verify the ATL static registrar's read-only token pointers.

The PE has no direct loads of these pointers. Five strings are pooled with
keyboard names. The other three occur uniquely in .rdata and precede the
pointer group in reverse declaration order, as in VC8's string pool.
"""
from verify_crt import address, leaf, require


SOURCE = "src/bulanci/ATL.cpp"
KEYBOARD = "src/bulanci/CKeybShow.cpp"
LABEL = 0x4224a0
SCAN_CODES = "?scanCodeNames@CKeybShow@@0PAPB_WA"
SYMBOLS = tuple(f"?sz{name}@ATL@@2QB_WB" for name in (
    "StringVal", "MultiStringVal", "DwordVal", "BinaryVal",
    "ValToken", "ForceRemove", "NoRemove", "Delete"))


def verify_tokens(units, objects, passed, scan, readonly, literal_address):
    """Resolve the target literals before comparing any pointer bytes."""
    if SOURCE not in units or not scan or LABEL not in passed:
        return {}
    table, pool = scan
    caller = passed[LABEL]
    require(caller["source"] == KEYBOARD and caller["symbol"].startswith("?BindingLabel@CKeybShow@@")
            and SCAN_CODES in caller["bindings"]
            and address(caller["bindings"][SCAN_CODES]) == table, "wrong keyboard label anchor")
    _, code = leaf.function(objects[KEYBOARD], LABEL, caller["symbol"], caller["bindings"])
    require(code == leaf.original(LABEL, caller["size"]), "unverified keyboard label caller")
    keyboard = units[KEYBOARD]
    loads = keyboard.sections[keyboard.symbol(caller["symbol"]).section].relocations
    require([(r.offset, r.type, r.addend) for r in loads if r.symbol.name == SCAN_CODES]
            == [(0x26, 6, 0)], "invalid scan-code name load")

    unit = units[SOURCE]
    symbols = [unit.symbol(name) for name in SYMBOLS]
    sec = unit.sections[symbols[0].section]
    require(sec.name == ".rdata" and not sec.comdat and sec.flags & 0xe0000040 == 0x40000040
            and sec.size == len(sec.data) == 4 * len(symbols)
            and len(sec.relocations) == len(symbols), "invalid ATL registrar section")
    relocated = bytearray(sec.data)
    unique = {}
    base, data = readonly
    relocations = sorted(sec.relocations, key=lambda r: r.offset)
    for i, (sym, rel) in enumerate(zip(symbols, relocations)):
        require(sym.section == sec.index and sym.storage == 2 and not sym.type
                and sym.value == rel.offset == 4 * i and rel.type == 6 and not rel.addend,
                "invalid ATL registrar relocation " + sym.name)
        target = rel.symbol
        literal = unit.sections.get(target.section)
        require(target.name.startswith("??_C@_1") and target.storage == 2 and not target.type
                and not target.value and literal and literal.name == ".rdata"
                and literal.flags & 0xe0000040 == 0x40000040 and literal.selection == 2
                and not literal.relocations and literal.size == len(literal.data)
                and literal.size >= 4 and not literal.size % 2 and literal.data.endswith(b"\0\0"),
                "invalid ATL registrar literal")
        if target.name in pool:
            va, shared = pool[target.name]
            offset = va - base
            require(offset >= 0 and shared == literal.data == data[offset:offset + literal.size],
                    "conflicting ATL and keyboard string")
        else:
            va = literal_address(unit, target, readonly)
            unique[sym.name] = (va, SOURCE, target.name, literal.data, False)
        leaf.relocate(relocated, 0, rel.offset, rel.type, va)

    require(tuple(unique) == SYMBOLS[4:7], "unexpected ATL registrar string sharing")
    # The first unshared token ends at the pointer group. Check each start
    # independently, without crediting the alignment gap between literals.
    first, *rest = unique.values()
    start = (first[0] + len(first[3]) + 3) & ~3
    cursor = first[0]
    for va, _, _, text, _ in rest:
        cursor -= (len(text) + 3) & ~3
        require(va == cursor, "unexpected ATL registrar literal order")
    offset = start - base
    require(data[offset:offset + len(relocated)] == relocated, "ATL registrar pointers differ")
    return {s.name: (start + s.value, relocated[s.value:s.value + 4], unique.get(s.name))
            for s in symbols}
