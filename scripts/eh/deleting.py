"""Comparison candidates for VC8 deleting destructors folded by the linker."""

from collections import defaultdict

import match_leaf as leaf


def _body(coff, sym, associated):
    sec = coff.sections.get(sym.section)
    if (
        not sec
        or not sec.comdat
        or sec.selection not in (1, 2)
        or sym.storage != 2
        or sym.type != 32
        or sym.value
        or sec.index in associated
        or sec.flags & 0x60000020 != 0x60000020
        or not 0 < sec.size == len(sec.data)
        or [s for s in sec.symbols if s.type == 32] != [sym]
    ):
        return None
    refs = []
    end = 0
    for rel in sorted(sec.relocations, key=lambda r: r.offset):
        target = rel.symbol
        if (
            rel.addend
            or rel.offset < end
            or rel.offset + 4 > sec.size
            or any(sec.data[rel.offset : rel.offset + 4])
            or coff.symbols.get(rel.symbol_index) != target
        ):
            return None
        if sym.name.startswith("??_G"):
            if target.storage != 2 or target.section < 0:
                return None
            call = (
                rel.type == 20
                and target.type == 32
                and not target.value
                and target.name.startswith(("??1", "??3"))
            )
            table = (
                rel.type == 6
                and not target.type
                and target.name.startswith("??_7")
                and target.value == (4 if target.section else 0)
            )
            if not (call or table):
                return None
        elif rel.type != 20 or target.storage != 105 or target.type != 32:
            return None
        refs.append((rel.offset, rel.type, target.name))
        end = rel.offset + 4
    return sec.data, tuple(refs)


def _signature(name, body, scalars):
    data, refs = body
    if (
        name.startswith("??_G")
        and name.endswith("@@UAEPAXI@Z")
        and len(refs) == 2
        and refs[1][1:] == (20, "??3@YAXPAX@Z")
    ):
        return data, refs
    if name.startswith("??_E") and "@@W" in name and len(refs) == 1:
        stem, _, adjustment = name.rpartition("@@W")
        site, kind, target = refs[0]
        if adjustment.endswith("AEPAXI@Z") and target == stem + "@@UAEPAXI@Z" and target in scalars:
            return data, adjustment, site, kind, scalars[target]


def _matches(owner, body, rows, checked, references, scalars):
    va = checked[owner]
    row = rows[va]
    data, refs = body
    if row["symbol"] != owner or row["size"] != len(data):
        return False
    fixed = bytearray(data)
    for off, kind, target in refs:
        bound = row["bindings"].get(target)
        if not bound or references.get(target) != {bound}:
            return False
        if target.startswith("??1") and target not in checked:
            return False
        if target in checked and checked[target] != bound:
            return False
        if owner.startswith("??_E") and checked[scalars[target]] != bound:
            return False
        leaf.relocate(fixed, va, off, kind, bound)
    return fixed == leaf.original(va, len(data))


class Deleting:
    """Collect all copies, then compare only against independently checked owners."""

    def __init__(self):
        self.copies = defaultdict(set)

    def collect(self, coff):
        associated = {
            s.associative for s in coff.sections.values() if not s.name.startswith(".debug")
        }
        for sym in coff.symbols.values():
            if not sym.name.startswith(("??_G", "??_E")):
                continue
            if not sym.section and not sym.value and sym.storage in (2, 105) and sym.type == 32:
                continue
            self.copies[sym.name].add(_body(coff, sym, associated))

    def resolve(self, rows, checked, references, defaults):
        """Return weak slot and adjustor comparisons, never public function bindings."""
        bodies = {k: next(iter(v)) for k, v in self.copies.items() if len(v) == 1 and None not in v}
        scalars = {}
        adjusted = {}

        # A thunk's single relocation may differ by class only after its scalar
        # default has independently matched the same checked implementation.
        for prefix in ("??_G", "??_E"):
            groups = defaultdict(list)
            for name, body in bodies.items():
                if name.startswith(prefix):
                    key = _signature(name, body, scalars)
                    if key is not None:
                        groups[key].append(name)
            for names in groups.values():
                peers = [n for n in names if n in checked]
                if len(peers) != 1:
                    continue
                owner = peers[0]
                va = checked[owner]
                if not _matches(owner, bodies[owner], rows, checked, references, scalars):
                    continue
                for name in names:
                    if references.get(name, set()) - {va}:
                        continue
                    if prefix == "??_G":
                        weak = "??_E" + name[4:]
                        if (
                            defaults.get(weak) == {name}
                            and weak not in checked
                            and not references.get(weak, set()) - {va}
                        ):
                            scalars[weak] = owner
                    elif name != owner:
                        adjusted[name] = owner
        return {k: v for k, v in scalars.items() if "??_G" + k[4:] != v}, adjusted
