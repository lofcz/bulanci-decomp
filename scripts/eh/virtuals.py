"""Comparison-only VC8 virtual function and adjustor COMDAT folding."""

import re
from collections import defaultdict

import match_leaf as leaf
from eh.vtables import extract
from verify_eh import number, sites


def _body(coff, sym, children):
    sec = coff.sections.get(sym.section)
    if (
        not sec
        or sec.selection not in (1, 2)
        or sec.index in children
        or sym.storage != 2
        or sym.type != 32
        or sym.value
        or sec.flags & 0x60000020 != 0x60000020
        or [s for s in sec.symbols if s.type == 32] != [sym]
    ):
        return None
    calls = []
    try:
        relocations = list(sites(sec))
    except ValueError:
        return None
    for r in relocations:
        t = r.symbol
        if (
            r.type != 20
            or r.addend
            or t.storage != 2
            or t.value
            or t.type != 32
            or t.section < 0
            or any(sec.data[r.offset : r.offset + 4])
        ):
            return None
        calls.append((r.offset, t.name))
    return sec.data, tuple(calls)


def _identity(name):
    return name.partition("@")[0], name.partition("@@")[2]


_WORD = re.compile(r"[CDEFGHIJKM]|_N|[AP][AB](?:[XCDEFGHIJKM]|_W|[UV]\w+@[0-9]?@)")
_WORD_RESULT = re.compile(r"UAE(?:[HIJK]|PAX)XZ")


def _void_words(abi):
    """Count only unambiguous single-word VC8 thiscall arguments on x86."""
    if not abi.startswith("UAEX") or not abi.endswith("@Z"):
        return None
    args = abi[4:-2]
    words = 0
    references = 0
    while args:
        match = _WORD.match(args)
        if match:
            # VC8 remembers multi-character argument types for later reuse.
            if match.end() > 1:
                references += 1
            args = args[match.end():]
        elif args[0] in "0123456789" and int(args[0]) < references:
            args = args[1:]
        else:
            return None
        words += 1
    return words or None


def _compatible(name, owner, calls, installed):
    """Compare signatures only after the complete COMDATs agree."""
    if name not in installed:
        return False
    left = _identity(name)[1]
    right = _identity(owner)[1]
    if left == right:
        return True
    # No-argument x86 thiscall returns int, long and void* in EAX. Require
    # relocation-free bodies and independent installations of both slots.
    if not calls and owner in installed and _WORD_RESULT.fullmatch(left):
        return bool(_WORD_RESULT.fullmatch(right))
    words = _void_words(left)
    return words is not None and words == _void_words(right)


class Virtuals:
    def __init__(self):
        self.copies = defaultdict(set)
        self.installed = set()

    def collect(self, coff, tables, table_address):
        children = {
            s.associative for s in coff.sections.values() if not s.name.startswith(".debug")
        }
        for sym in coff.symbols.values():
            name = sym.name
            if (
                not name.startswith("?")
                or name.startswith("??")
                or "@?A0x" in name
                or not _identity(name)[1].startswith(("UAE", "UBE", "W"))
            ):
                continue
            if not sym.section and sym.storage == 2 and not sym.value and sym.type == 32:
                continue
            self.copies[name].add(_body(coff, sym, children))
        if tables and table_address:
            for table in extract(coff):
                if table.name in tables and table_address(table) == tables[table.name]:
                    cls = table.name[4:].partition("@@6B")[0]
                    self.installed.update(
                        s.target
                        for s in table.slots
                        if not s.fallback and s.target.partition("@")[2].startswith(cls + "@@U")
                    )

    def resolve(self, rows, public, references, excluded):
        """Reproduce each whole owner before comparing aliases. Never read a PE slot."""
        bodies = {n: next(iter(v)) for n, v in self.copies.items() if len(v) == 1 and None not in v}
        primary = {}
        adjusted = {}
        witnessed = set()
        for thunk in (False, True):
            groups = defaultdict(set)
            for name, (data, calls) in bodies.items():
                method, abi = _identity(name)
                if abi.startswith("W") != thunk:
                    continue
                if thunk:
                    if len(calls) != 1:
                        continue
                    target = calls[0][1]
                    stem, _, signature = target.partition("@@")
                    if (
                        stem != name.partition("@@")[0]
                        or not signature.startswith("U")
                        or not abi.endswith(signature[1:])
                        or target not in primary
                    ):
                        continue
                    calls = ((calls[0][0], primary[target]),)
                if all(t in public for _, t in calls):
                    groups[(method, abi) if thunk else (), data, calls].add(name)
            for (_, data, calls), names in groups.items():
                peers = names & public.keys()
                if len(peers) != 1:
                    continue
                (owner,) = peers
                va = public[owner]
                row = rows[va]
                if row["symbol"] != owner or row["size"] != len(data):
                    continue
                fixed = bytearray(data)
                for (offset, callee), (_, raw) in zip(calls, bodies[owner][1]):
                    if raw not in row["bindings"] or number(row["bindings"][raw]) != public[callee]:
                        break
                    leaf.relocate(fixed, va, offset, 20, public[callee])
                else:
                    if fixed != leaf.original(va, len(fixed)):
                        continue
                    if thunk:
                        witnessed.add(calls[0][1])
                    for name in names:
                        if name != owner and (name in excluded or references[name] - {va}):
                            continue
                        if thunk:
                            adjusted[name] = owner
                        elif _identity(name) == _identity(owner) or _compatible(
                            name, owner, calls, self.installed
                        ):
                            primary[name] = owner
        # A checked adjustor witnesses its family of otherwise identical primary
        # methods. Other methods must occur on their own installed class table.
        return {
            n: o
            for n, o in (primary | adjusted).items()
            if n != o and (n in adjusted or n in self.installed or o in witnessed)
        }
