"""Independently verified external function addresses for RTTI checks."""

from collections import defaultdict
from struct import unpack_from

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
        need(row["symbol"] not in seen, "duplicate owner symbol")
        end = va + number(row["size"])
        seen.add(row["symbol"])
        units[row["source"]].append((va, row))

    owners = {}
    references = defaultdict(set)
    defaults = defaultdict(set)
    for source, group in units.items():
        try:
            obj = objects(source) if callable(objects) else objects[source]
        except (OSError, KeyError) as error:
            raise ValueError(f"missing unit {source}") from error
        need(obj, f"empty unit {source}")
        coff = parsed(obj)
        for sym in coff.symbols.values():
            if sym.name.startswith("??_E"):
                # Strong declarations and inconsistent weak records veto the fallback.
                defaults[sym.name].add(_scalar_default(coff, sym))
        for va, row in group:
            name = row["symbol"]
            refs = verified_parent(obj, row)
            owner = owner_symbol(coff, name)
            need(owner.type == 32 and owner.section > 0 and not owner.value, "invalid owner")
            if owner.storage == 2:  # IMAGE_SYM_CLASS_EXTERNAL
                owners[name] = va
            for rel in refs:
                symbol = rel.symbol
                if symbol.storage in (2, 105) and symbol.name != name:  # external or weak
                    references[symbol.name].add(number(row["bindings"][symbol.name]))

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
    return functions, metadata, fallbacks
