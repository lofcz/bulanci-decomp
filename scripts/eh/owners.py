"""Independently verified external function addresses for RTTI checks."""

from collections import defaultdict
from struct import unpack_from

import match_leaf as leaf
from eh.deleting import Deleting
from verify_eh import need, number, owner_symbol, parsed, verified_parent


def _scalar_default(coff, sym):
    """VC8 weak vector deleting destructor with a corresponding scalar default."""
    if sym.storage != 105 or sym.type != 32 or sym.section or sym.value or len(sym.aux) != 1:
        return None
    index, search = unpack_from("<II", sym.aux[0])
    target = coff.symbols.get(index)
    if (
        search == 2
        and target
        and target.storage == 2
        and target.type == 32
        and not target.section
        and not target.value
        and target.name == "??_G" + sym.name[4:]
    ):
        return target.name
    return None


def _leaf_methods(coff, definitions):
    """Keep only whole, relocation-free virtual methods, including all emitted copies."""
    associated = {s.associative for s in coff.sections.values() if not s.name.startswith(".debug")}
    for sym in coff.symbols.values():
        if "@@U" not in sym.name or not sym.name.startswith("?") or sym.name.startswith("??"):
            continue
        if not sym.section and sym.storage == 2 and not sym.value and sym.type == 32:
            continue
        sec = coff.sections.get(sym.section)
        if (
            sym.storage == 2
            and sym.type == 32
            and not sym.value
            and sec
            and sec.selection in (1, 2)
            and sec.index not in associated
            and sec.flags & 0x60000020 == 0x60000020
            and not sec.relocations
            and 0 < sec.size == len(sec.data)
            and sum(s.type == 32 for s in sec.symbols) == 1
        ):
            definitions[sym.name].add(sec.data)
        else:
            definitions[sym.name].add(None)


def _folded_methods(owners, rows, definitions, thunks, references):
    """Require a checked adjustor thunk to identify the VA before comparing bytes."""
    folded = {}
    for name in thunks - owners.keys():
        if len(references[name]) != 1 or len(definitions[name]) != 1:
            continue
        (va,) = references[name]
        if va not in rows:
            continue
        owner = rows[va]["symbol"]
        if owners.get(owner) != va or definitions[owner] != definitions[name]:
            continue
        # The result and calling convention must agree, even across unrelated classes.
        if (
            owner.partition("@")[0] != name.partition("@")[0]
            or owner.partition("@@")[2] != name.partition("@@")[2]
        ):
            continue
        (body,) = definitions[name]
        if body and len(body) == rows[va]["size"] and body == leaf.original(va, len(body)):
            folded[name] = owner
    return folded


def verify_owners(rows, objects, approved=None):
    """Replay checker-passed rows against the same full objects, keyed by source.

    A relocation can disqualify a conflicting definition, never supply one.
    Missing objects or failed replays invalidate the entire audit.
    """
    units = defaultdict(list)
    seen = set()
    end = 0
    for va, row in sorted(rows.items()):
        need(va == number(row["va"]) and va >= end, "inconsistent owner range")
        key = row["source"], row["symbol"]
        need(key not in seen, "duplicate owner symbol in unit")
        end = va + number(row["size"])
        seen.add(key)
        units[row["source"]].append((va, row))

    owners = {}
    storage = {}
    references = defaultdict(set)
    defaults = defaultdict(set)
    definitions = defaultdict(set)
    deleting = Deleting()
    thunks = set()
    for source, group in units.items():
        try:
            obj = objects(source) if callable(objects) else objects[source]
        except (OSError, KeyError) as error:
            raise ValueError(f"missing unit {source}") from error
        need(obj, f"empty unit {source}")
        coff = parsed(obj)
        _leaf_methods(coff, definitions)
        deleting.collect(coff)
        for sym in coff.symbols.values():
            if sym.name.startswith("??_E"):
                # Strong declarations and inconsistent weak records veto the fallback.
                defaults[sym.name].add(_scalar_default(coff, sym))
        for va, row in group:
            name = row["symbol"]
            refs = verified_parent(obj, row)
            owner = owner_symbol(coff, name)
            need(owner.type == 32 and owner.section > 0 and not owner.value, "invalid owner")
            # Only IMAGE_SYM_CLASS_STATIC definitions are private to each unit.
            need(name not in storage or storage[name] == owner.storage == 3, "duplicate owner symbol")
            storage[name] = owner.storage
            if owner.storage == 2:  # IMAGE_SYM_CLASS_EXTERNAL
                owners[name] = va
            for rel in refs:
                symbol = rel.symbol
                if symbol.storage in (2, 105) and symbol.name != name:  # external or weak
                    references[symbol.name].add(number(row["bindings"][symbol.name]))
                    if (
                        owner.storage == symbol.storage == 2
                        and symbol.type == 32
                        and not rel.addend
                        and not symbol.value
                        and rel.type == 20
                        and "@@U" in symbol.name
                        and name.startswith(symbol.name.partition("@@")[0] + "@@W")
                    ):
                        thunks.add(symbol.name)

    checked = set(owners)
    for name, value in (approved or {}).items():
        va = number(value)
        need(
            owners.setdefault(name, va) == va and not references[name] - {va},
            "conflicting external " + name,
        )
    functions = {name: va for name, va in owners.items() if not references[name] - {va}}
    metadata = {}
    for name, addresses in references.items():
        if name.startswith(("??_7", "??_R")):
            need(len(addresses) == 1, "conflicting metadata references " + name)
            metadata[name] = next(iter(addresses))
    # SEARCH_LIBRARY can be overridden. These are comparison candidates for
    # individual weak slots only, never exported as public function bindings.
    fallbacks = {}
    for name, choices in defaults.items():
        if name in owners or len(choices) != 1:
            continue
        target = next(iter(choices))
        if target in checked and target in functions and not references[name] - {functions[target]}:
            fallbacks[name] = target
    public = {k: v for k, v in functions.items() if k in checked}
    folded = _folded_methods(
        public,
        rows,
        definitions,
        thunks - owners.keys(),
        references,
    )
    # A separately approved strong override also invalidates dependent adjustors.
    for name in defaults.keys() & owners.keys():
        defaults[name].add(None)
    weak, adjusted = deleting.resolve(rows, public, references, defaults)
    for name, target in (weak | adjusted).items():
        if name not in owners and name not in fallbacks:
            folded[name] = target
    return functions, metadata, fallbacks, folded
