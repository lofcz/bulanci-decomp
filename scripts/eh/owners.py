"""Independently verified external function addresses for RTTI checks."""

from collections import defaultdict
from struct import unpack_from

from eh.deleting import Deleting
from eh.virtuals import Virtuals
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


def _adjustor_target(name, refs):
    """The one REL32 must name the unadjusted method of the same class."""
    if len(refs) != 1:
        return None
    rel = refs[0]
    target = rel.symbol
    stem, _, abi = name.partition("@@")
    method, _, signature = target.name.partition("@@")
    if (
        rel.type == 20
        and not rel.addend
        and target.storage == (105 if name.startswith("??_E") else 2)
        and target.type == 32
        and not target.value
        and method == stem
        and signature.startswith("U")
        and abi.endswith(signature[1:])
    ):
        return target.name
    return None


def verify_owners(rows, objects, approved=None, *, table_address=None):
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
    adjustors = {}
    virtuals = Virtuals()
    deleting = Deleting()
    for source, group in units.items():
        try:
            obj = objects(source) if callable(objects) else objects[source]
        except (OSError, KeyError) as error:
            raise ValueError(f"missing unit {source}") from error
        need(obj, f"empty unit {source}")
        coff = parsed(obj)
        installed = {}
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
            need(
                name not in storage or storage[name] == owner.storage == 3, "duplicate owner symbol"
            )
            storage[name] = owner.storage
            if owner.storage == 2:  # IMAGE_SYM_CLASS_EXTERNAL
                owners[name] = va
                if name.partition("@@")[2].startswith("W"):
                    adjustors[name] = _adjustor_target(name, refs)
            for rel in refs:
                symbol = rel.symbol
                if symbol.storage in (2, 105) and symbol.name != name:  # external or weak
                    references[symbol.name].add(number(row["bindings"][symbol.name]))
                    if (
                        owner.storage == symbol.storage == 2
                        and (name.startswith(("??0", "??1")) or "@@SA" in name)
                        and rel.type == 6
                        and not rel.addend
                        and symbol.name.startswith("??_7")
                        and symbol.section > 0
                        and symbol.value == 4
                        and symbol.type == 0
                    ):
                        installed[symbol.name] = number(row["bindings"][symbol.name])
        virtuals.collect(coff, installed, table_address)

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
    folded = virtuals.resolve(rows, public, references, owners)
    # A separately approved strong override also invalidates dependent adjustors.
    for name in defaults.keys() & owners.keys():
        defaults[name].add(None)
    weak, adjusted = deleting.resolve(rows, public, references, defaults)
    for name, target in (weak | adjusted).items():
        if name not in owners and name not in fallbacks:
            folded[name] = target
    # A directly checked thunk can replay with its old binding even after the
    # linker-selected weak default or a folded implementation has changed.
    for name, target in adjustors.items():
        vector = name.startswith("??_E")
        copies = (deleting if vector else virtuals).copies[name]
        if not target or len(copies) != 1 or None in copies:
            functions.pop(name, None)
            continue
        primary = "??_G" + target[4:] if vector else target
        if vector and defaults[target] != {primary}:
            functions.pop(name, None)
            continue
        bound = number(rows[owners[name]]["bindings"][target])
        peer = folded.get(target, primary)
        # A filtered unit check can omit a callee. If its address has a
        # checked owner, sharing that address requires a proven fold.
        if (bound in rows or peer in owners) and functions.get(peer) != bound:
            functions.pop(name, None)
    folded = {name: peer for name, peer in folded.items() if peer in functions}
    return functions, metadata, fallbacks, folded
