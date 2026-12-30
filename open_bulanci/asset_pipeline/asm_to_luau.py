#!/usr/bin/env python3
"""Compile Bulánci script resources or disassemblies into structured Luau."""

from __future__ import annotations

import argparse
import json
import mmap
import re
import struct
import sys
from dataclasses import dataclass, field
from graphlib import CycleError, TopologicalSorter
from pathlib import Path
from typing import Optional, Union

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "bulanci_unpack"))
import bulanci_unpack as unpack

OPCODES = {name for table in unpack._SCRIPT_OPCODES.values() for name, _ in table.values()}
SCRIPT_KINDS = {"Script": "level_script", "HelpScript": "help_script", "HistoryScript": "history_script"}
LUAU_LOCAL_LIMIT = 200

# Comparison opcodes: name -> Lua operator. ``IfX(a, b, target)`` means
# "if a <op> b then goto target; else fall through".
IF_OPS = {
    "IfEqual": "==",
    "IfLess": "<",
    "IfGreater": ">",
    "IfLessEqual": "<=",
    "IfGreaterEqual": ">=",
    "IfLessEq": "<=",
    "IfGreaterEq": ">=",
    "IfNotEqual": "~=",
}



# --------------------------------------------------------------------------
# Expression IR
# --------------------------------------------------------------------------
@dataclass
class Num:
    value: int

@dataclass
class Str:
    value: str

@dataclass
class FnRef:
    addr: int

@dataclass
class Op:
    """A generic opcode expression, e.g. ``CreateImage(x, y, 65643)``."""
    name: str
    args: list

@dataclass
class Anim:
    x: object
    y: object
    flags: int
    tracks: list

@dataclass
class Sw:
    """``Switch(scrut; v0=>L0, ...)`` (opcode 24). Only appears top-level."""
    name: str
    scrut: object
    cases: list  # list[(value:int, target:int)]


Expr = Union[Num, Str, FnRef, Op, Anim, Sw]


# --------------------------------------------------------------------------
# Tokenizer for a single command string
# --------------------------------------------------------------------------
_TOKEN_RE = re.compile(
    r"""
      (?P<WS>\s+)
    | (?P<STRING>"(?:\\.|[^"\\])*")
    | (?P<FNREF>fn@0x[0-9A-Fa-f]+)
    | (?P<EXPORT>export\#\d+)
    | (?P<ARROW>=>)
    | (?P<NUMBER>-?0x[0-9A-Fa-f]+|-?\d+)
    | (?P<IDENT>[A-Za-z_][A-Za-z0-9_]*)
    | (?P<PUNCT>[()\[\],;=])
    """,
    re.VERBOSE,
)


@dataclass
class Tok:
    kind: str
    text: str


def tokenize(s: str) -> list:
    out = []
    pos = 0
    while pos < len(s):
        m = _TOKEN_RE.match(s, pos)
        if not m:
            raise ValueError(f"tokenize: junk at {pos}: {s[pos:pos+20]!r} (in {s!r})")
        pos = m.end()
        kind = m.lastgroup
        if kind == "WS":
            continue
        out.append(Tok(kind, m.group()))
    return out


class _P:
    def __init__(self, toks, private_exports):
        self.toks = toks
        self.private_exports = private_exports
        self.i = 0

    def peek(self) -> Optional[Tok]:
        return self.toks[self.i] if self.i < len(self.toks) else None

    def next(self) -> Tok:
        t = self.toks[self.i]
        self.i += 1
        return t

    def expect(self, text: str) -> Tok:
        t = self.peek()
        if t is None or t.text != text:
            raise ValueError(f"expected {text!r}, got {t}")
        return self.next()


def _num(t: Tok) -> int:
    value = int(t.text, 16) if t.text.lower().startswith(("0x", "-0x")) else int(t.text)
    if not -(1 << 31) <= value < 1 << 32:
        raise ValueError(f"script operand outside a 32-bit word: {t.text}")
    return value - (1 << 32) if value >= 1 << 31 else value


def strip_inline_comment(cmd: str) -> str:
    """Drop a trailing ``  ; ...`` annotation the disassembler appends to some
    instructions (e.g. ``CreateImage(...)  ; res 0x10030 <slug>``).

    Only a ``;`` at paren/bracket depth 0 and outside a string literal starts
    the comment -- the ``;`` inside ``Switch(scrut; cases)`` lives at depth >= 1
    and string contents are skipped.
    """
    depth = 0
    in_str = False
    esc = False
    for i, ch in enumerate(cmd):
        if in_str:
            if esc:
                esc = False
            elif ch == "\\":
                esc = True
            elif ch == '"':
                in_str = False
            continue
        if ch == '"':
            in_str = True
        elif ch in "([":
            depth += 1
        elif ch in ")]":
            depth -= 1
        elif ch == ";" and depth == 0:
            return cmd[:i].rstrip()
    return cmd.rstrip()


def parse_command(s: str, private_exports=None) -> Expr:
    """Parse one disassembly command string into an Expr."""
    p = _P(tokenize(s), private_exports or {})
    node = parse_expr(p)
    if p.peek() is not None:
        raise ValueError(f"trailing tokens after {node}: {p.peek()} (in {s!r})")
    return node


def parse_expr(p: _P) -> Expr:
    t = p.peek()
    if t is None:
        raise ValueError("unexpected end of command")
    if t.kind == "NUMBER":
        p.next()
        return Num(_num(t))
    if t.kind == "STRING":
        p.next()
        return Str(json.loads(t.text))
    if t.kind == "FNREF":
        p.next()
        return FnRef(int(t.text[len("fn@"):], 16))
    if t.kind == "EXPORT":
        p.next()
        index = int(t.text.split("#")[1])
        if index in p.private_exports:
            return FnRef(p.private_exports[index])
        return Op("Export", [Num(index)])
    if t.kind == "IDENT":
        name = t.text
        p.next()
        if p.peek() is not None and p.peek().text == "(":
            return parse_call(p, name)
        return Op(name, [])
    raise ValueError(f"unexpected token {t}")


def parse_call(p: _P, name: str) -> Expr:
    p.expect("(")
    if name in ("Switch", "Select"):
        scrut = parse_expr(p)
        cases = []
        if p.peek() is not None and p.peek().text == ";":
            p.next()
            while p.peek() is not None and p.peek().text != ")":
                val = _num(p.next())
                p.expect("=>")
                lbl = _num(p.next())
                cases.append((val, lbl))
                if p.peek() is not None and p.peek().text == ",":
                    p.next()
        p.expect(")")
        return Sw(name, scrut, cases)
    if name == "CreateAnim":
        x = parse_expr(p); p.expect(",")
        y = parse_expr(p); p.expect(",")
        legacy = p.peek() is not None and p.peek().text == "delay"
        p.expect("delay" if legacy else "flags")
        p.expect("=")
        flags = _num(p.next())
        p.expect(",")
        p.expect("frames" if legacy else "tracks")
        p.expect("=")
        p.expect("[")
        tracks = []
        while p.peek() is not None and p.peek().text != "]":
            tracks.append(_num(p.next()))
            if p.peek() is not None and p.peek().text == ",":
                p.next()
        p.expect("]")
        p.expect(")")
        return Anim(x, y, flags, tracks)
    args = []
    while p.peek() is not None and p.peek().text != ")":
        args.append(parse_arg(p))
        if p.peek() is not None and p.peek().text == ",":
            p.next()
    p.expect(")")
    return Op(name, args)


def parse_arg(p: _P) -> Expr:
    t = p.peek()
    # kwarg "name=expr" (textstyle count=) -> keep only the value
    if t is not None and t.kind == "IDENT":
        nxt = p.toks[p.i + 1] if p.i + 1 < len(p.toks) else None
        if nxt is not None and nxt.text == "=":
            p.next(); p.next()
            return parse_arg(p)
    if t is not None and t.text == "[":
        p.next()
        items = []
        while p.peek() is not None and p.peek().text != "]":
            items.append(parse_expr(p))
            if p.peek() is not None and p.peek().text == ",":
                p.next()
        p.expect("]")
        return Op("__list__", items)
    return parse_expr(p)


# --------------------------------------------------------------------------
# .asm parsing -> Function IR
# --------------------------------------------------------------------------
@dataclass
class Instr:
    off: int
    raw: str                 # the original command text (for diagnostics)
    node: Optional[Expr]     # parsed expr, or None if it failed to parse
    err: Optional[str] = None


@dataclass
class Function:
    start: int
    is_export: bool
    export_index: Optional[int]
    name: str                # emitted Lua name (role for exports, curated/gen otherwise)
    params: list             # parameter names (from curated signature, may be derived)
    doc: str                 # docstring (from .asm comment)
    var_count: int
    instrs: list = field(default_factory=list)  # list[Instr], offset-sorted
    slot_names: dict = field(default_factory=dict)


_HDR_RE = re.compile(
    r"^fn (?:export#(?P<idx>\d+) )?@ (?P<addr>0x[0-9A-Fa-f]+)"
    r"(?::|  ; (?P<info>.*))?\s*$"
)
_SIG_RE = re.compile(r"^(?P<name>[A-Za-z_]\w*)\((?P<params>[^)]*)\)\s*(?:--\s*(?P<doc>.*))?$")
_INSTR_RE = re.compile(r"^\s+@(?P<addr>0x[0-9A-Fa-f]+)\s+(?P<cmd>.*)$")
_VARCOUNT_RE = re.compile(r"^\s*;\s*varCount=(?P<n>\d+)\s*$")


def _parse_header(line: str):
    m = _HDR_RE.match(line)
    if not m:
        return None
    addr = int(m.group("addr"), 16)
    idx = m.group("idx")
    idx = int(idx) if idx is not None else None
    info = (m.group("info") or "").strip()
    name = None
    params = None
    doc = ""
    sig = _SIG_RE.match(info) if info else None
    if sig:
        name = sig.group("name")
        params = [p.strip() for p in sig.group("params").split(",") if p.strip()]
        doc = (sig.group("doc") or "").strip()
    elif info:
        doc = info  # free-form comment (e.g. "helper (call-target)")
    return addr, idx, name, params, doc


def parse_asm(text: str, kind=None) -> list:
    """Parse ``.asm`` text into a list of :class:`Function` (offset-bounded)."""
    lines = text.split("\n")
    if kind is None:
        kind = "help_script" if any(line.startswith("fn ") and "BuildPage(" in line for line in lines) else "level_script"
    exports = unpack._LEVEL_SCRIPT_EXPORTS if kind == "level_script" else unpack._PAGE_SCRIPT_EXPORTS

    # Pass 1: locate every function header (addr + metadata + body line span).
    headers = []  # (addr, idx, name, params, doc, body_line_start)
    for li, line in enumerate(lines):
        h = _parse_header(line)
        if h is not None:
            headers.append((*h, li))

    private_exports = {
        idx: addr for addr, idx, *_ in headers
        if kind == "level_script" and idx is not None and idx not in exports
    }
    definitions = {addr for addr, idx, *_ in headers if idx not in private_exports}
    entry_addrs = sorted({h[0] for h in headers})
    INF = 1 << 30

    def next_start(addr: int) -> int:
        for a in entry_addrs:
            if a > addr:
                return a
        return INF

    funcs = []
    for hi, (addr, idx, name, params, doc, line0) in enumerate(headers):
        if idx in private_exports:
            if addr in definitions:
                continue
            definitions.add(addr)
        bound = next_start(addr)
        line_end = headers[hi + 1][5] if hi + 1 < len(headers) else len(lines)
        var_count = 0
        instrs = []
        for line in lines[line0 + 1:line_end]:
            mv = _VARCOUNT_RE.match(line)
            if mv:
                var_count = int(mv.group("n"))
                continue
            mi = _INSTR_RE.match(line)
            if not mi:
                continue  # blank / unreachable-tail comment / etc.
            ioff = int(mi.group("addr"), 16)
            if ioff >= bound:
                continue  # over-walked tail belonging to the next function
            cmd = strip_inline_comment(mi.group("cmd").strip())
            try:
                node = parse_command(cmd, private_exports)
                instrs.append(Instr(ioff, cmd, node))
            except (ValueError, IndexError, TypeError) as exc:
                instrs.append(Instr(ioff, cmd, None, str(exc)))
        instrs.sort(key=lambda x: x.off)

        is_export = idx is not None and idx not in private_exports
        if idx in exports:
            signature = _SIG_RE.fullmatch(exports[idx][0])
            disp = signature["name"]
            params = [arg.strip() for arg in signature["params"].split(",") if arg.strip()]
        elif is_export:
            disp = f"export_{idx}"
        elif name:
            disp = name
        else:
            disp = f"fn_0x{addr:04x}"
        funcs.append(Function(
            start=addr, is_export=is_export, export_index=idx, name=disp,
            params=params or [], doc=doc, var_count=var_count, instrs=instrs,
        ))
    return funcs


# --------------------------------------------------------------------------
# Instruction classification + CFG
# --------------------------------------------------------------------------
def classify(node: Expr):
    """Return a terminator/stmt tuple for a top-level instruction node."""
    if isinstance(node, Sw) and node.name == "Switch" and node.cases:
        return ("switch", node.scrut, node.cases)
    if isinstance(node, Op):
        if node.name == "Goto":
            return ("goto", node.args[0].value)
        if node.name == "Return":
            return ("return", node.args[0] if node.args else Num(0))
        if node.name in IF_OPS:
            return ("if", node.name, node.args[0], node.args[1], node.args[2].value)
    return ("stmt", node)


def is_terminator_node(node: Expr) -> bool:
    if isinstance(node, Sw):
        return True
    if isinstance(node, Op) and (node.name in IF_OPS or node.name in ("Goto", "Return")):
        return True
    return False


@dataclass
class Block:
    off: int                      # leader offset
    stmts: list = field(default_factory=list)   # list[Expr] side-effecting
    term: tuple = ("fallthrough", None)          # terminator descriptor
    succs: list = field(default_factory=list)    # list[(label, target_off)]


@dataclass
class CFG:
    func: Function
    entry: int
    blocks: dict                  # off -> Block (reachable only)
    order: list                   # reachable offsets in original order


def build_cfg(func: Function) -> CFG:
    instrs = func.instrs
    if not instrs:
        raise ValueError(f"{func.name}: empty function at {func.start:#x}")

    offs = [ins.off for ins in instrs]
    off_set = set(offs)
    entry = offs[0]

    # ---- find leaders ----
    leaders = {entry}
    for k, ins in enumerate(instrs):
        if ins.node is None:
            continue
        cl = classify(ins.node)
        kind = cl[0]
        nxt = offs[k + 1] if k + 1 < len(offs) else None
        if kind == "if":
            tgt = cl[4]
            if tgt in off_set:
                leaders.add(tgt)
            if nxt is not None:
                leaders.add(nxt)
        elif kind == "goto":
            tgt = cl[1]
            if tgt in off_set:
                leaders.add(tgt)
            if nxt is not None:
                leaders.add(nxt)
        elif kind == "switch":
            for _v, t in cl[2]:
                if t in off_set:
                    leaders.add(t)
            if nxt is not None:
                leaders.add(nxt)
        elif kind == "return":
            if nxt is not None:
                leaders.add(nxt)

    # ---- build blocks ----
    blocks: dict = {}
    cur: Optional[Block] = None
    for k, ins in enumerate(instrs):
        if ins.off in leaders:
            cur = Block(off=ins.off)
            blocks[ins.off] = cur
        nxt = offs[k + 1] if k + 1 < len(offs) else None
        node = ins.node
        cl = classify(node) if node is not None else ("stmt", node)
        kind = cl[0]
        if kind == "stmt":
            cur.stmts.append(node)
            # if the next instr is a leader, this block falls through
            if nxt is not None and nxt in leaders:
                cur.term = ("fallthrough", nxt)
                cur.succs = [("", nxt)]
        elif kind == "return":
            cur.term = ("return", cl[1])
            cur.succs = []
        elif kind == "goto":
            cur.term = ("goto", cl[1])
            cur.succs = [("", cl[1])]
        elif kind == "if":
            _, opname, a, b, tgt = cl
            cur.term = ("if", opname, a, b, tgt, nxt)
            cur.succs = [("then", tgt), ("else", nxt)]
        elif kind == "switch":
            _, scrut, cases = cl
            cur.term = ("switch", scrut, cases, nxt)
            cur.succs = [("case", t) for _v, t in cases] + [("default", nxt)]
        # If we appended a stmt and the next instr is NOT a leader, the block
        # continues; nothing to do.

    # ---- reachability from entry (drops garbage / unreachable tail) ----
    reachable = set()
    stack = [entry]
    while stack:
        o = stack.pop()
        if o in reachable or o not in blocks:
            continue
        reachable.add(o)
        for _lbl, t in blocks[o].succs:
            if t not in blocks:
                raise ValueError(f"{func.name}: invalid branch from {o:#x} to {t}")
            if t not in reachable:
                stack.append(t)

    for off in reachable:
        if None in blocks[off].stmts:
            bad = next(ins for ins in instrs if ins.off >= off and ins.err)
            raise ValueError(f"{func.name} at {bad.off:#x}: {bad.raw} ({bad.err})")
        if blocks[off].term == ("fallthrough", None):
            raise ValueError(f"{func.name}: unterminated block at {off:#x}")
    rblocks = {o: b for o, b in blocks.items() if o in reachable}
    rorder = [o for o in sorted(reachable)]
    return CFG(func, entry, rblocks, rorder)


# --------------------------------------------------------------------------
# Dominators / post-dominators / natural loops
# --------------------------------------------------------------------------
EXIT = -1  # virtual exit node for post-dominator computation


def _preds(succ_map):
    pred = {n: set() for n in succ_map}
    for n, ss in succ_map.items():
        for s in ss:
            pred.setdefault(s, set()).add(n)
    return pred


def _idoms(entry, succ_map):
    """Immediate dominators (simple iterative set algorithm)."""
    nodes = list(succ_map)
    pred = _preds(succ_map)
    alln = set(nodes)
    dom = {n: set(alln) for n in nodes}
    dom[entry] = {entry}
    changed = True
    while changed:
        changed = False
        for n in nodes:
            if n == entry:
                continue
            ps = [p for p in pred.get(n, ()) if p in dom]
            inter = set(alln)
            if ps:
                inter = set.intersection(*(dom[p] for p in ps))
            new = {n} | inter
            if new != dom[n]:
                dom[n] = new
                changed = True
    idom = {}
    for n in nodes:
        if n == entry:
            continue
        cands = dom[n] - {n}
        # immediate dominator = the candidate dominated by all others (the
        # one with the largest dominator set among candidates).
        idom[n] = max(cands, key=lambda c: len(dom[c])) if cands else entry
    return idom, dom


def _build_succ(cfg: CFG):
    """Forward successor map over reachable blocks (targets within cfg)."""
    succ = {}
    for o, blk in cfg.blocks.items():
        ss = []
        for _lbl, t in blk.succs:
            if t in cfg.blocks:
                ss.append(t)
        succ[o] = ss
    return succ


def _post_idoms(succ):
    """Immediate post-dominators (dominators on the reversed graph)."""
    rev = {n: [] for n in succ}
    rev[EXIT] = []
    for n, ss in succ.items():
        for s in ss or [EXIT]:
            rev[s].append(n)
    reaches_exit = set()
    pending = [EXIT]
    while pending:
        node = pending.pop()
        if node not in reaches_exit:
            reaches_exit.add(node)
            pending.extend(rev[node])
    rev[EXIT].extend(node for node in succ if node not in reaches_exit)
    pidom, _ = _idoms(EXIT, rev)
    return pidom


def _natural_loops(cfg: CFG, succ, idom, dom):
    """Return {header_off: set(loop_block_offs)} for reducible back-edges."""
    pred = _preds(succ)
    loops = {}
    for n in cfg.blocks:
        for s in succ[n]:
            # back-edge: s dominates n
            if s in dom.get(n, ()):  # s is a dominator of n
                header = s
                body = {header}
                stack = [n]
                while stack:
                    x = stack.pop()
                    if x not in body:
                        body.add(x)
                        for p in pred.get(x, ()):
                            stack.append(p)
                loops.setdefault(header, set()).update(body)
    return loops


# --------------------------------------------------------------------------
# Expression emitter (Expr -> Luau source string)
# --------------------------------------------------------------------------
def _snake(name: str) -> str:
    out = []
    for i, ch in enumerate(name):
        if ch.isupper() and i > 0 and not name[i - 1].isupper():
            out.append("_")
        out.append(ch.lower())
    return "".join(out)


_INV_OP = {"==": "~=", "~=": "==", "<": ">=", ">": "<=", "<=": ">", ">=": "<"}


def expressions(node):
    yield node
    if isinstance(node, Op):
        for arg in node.args:
            yield from expressions(arg)
    elif isinstance(node, Sw):
        yield from expressions(node.scrut)
    elif isinstance(node, Anim):
        yield from expressions(node.x)
        yield from expressions(node.y)


def _integer(value):
    return Op("IntConst", [Num(value)])


def _local(index):
    return Op("GetLocalVar", [Num(index)])


def _literal(node):
    if isinstance(node, Op) and node.name == "IntConst" and len(node.args) == 1:
        node = node.args[0]
    return node.value if isinstance(node, Num) else None


def _destination(call, teleport, actor):
    if not isinstance(call, Op) or call.name != "Call" or len(call.args) != 4:
        return None
    if call.args[:2] != [FnRef(teleport), actor]:
        return None
    x, y = map(_literal, call.args[2:])
    if x is not None and y is not None:
        return x, y


def _returns(block, value):
    return not block.stmts and block.term[0] == "return" and _literal(block.term[1]) == value


def _exit_rotation(cfg, teleport):
    blocks = cfg.blocks
    entry = blocks[cfg.entry]
    if cfg.func.var_count != 2 or entry.term[0] != "fallthrough":
        return None
    first, index, actor = map(_local, range(3))
    switch = blocks[entry.term[1]]
    if switch.stmts or switch.term[:2] != ("switch", index):
        return None
    cases = dict(switch.term[2])
    count = len(cases)
    if not 2 <= count <= 255 or len(switch.term[2]) != count or set(cases) != set(range(count)):
        return None
    if entry.stmts != [
        Op("SetLocalVar", [Num(0), Op("Rand", [_integer(0), _integer(count - 1)])]),
        Op("SetLocalVar", [Num(1), first]),
    ]:
        return None
    destinations = []
    increment = None
    for key in range(count):
        attempt = blocks[cases[key]]
        if attempt.stmts or attempt.term[:2] != ("if", "IfEqual"):
            return None
        _, _, call, success, hit, miss = attempt.term
        point = _destination(call, teleport, actor)
        if point is None or success != _integer(1) or not _returns(blocks[hit], 1):
            return None
        advance = blocks[miss]
        if advance.stmts or advance.term[0] != "goto":
            return None
        if increment is not None and increment.off != advance.term[1]:
            return None
        increment = blocks[advance.term[1]]
        destinations.append(point)
    if increment.stmts != [Op("SetLocalVar", [Num(1), Op("Add", [index, _integer(1)])])]:
        return None
    if increment.term[:4] != ("if", "IfNotEqual", index, _integer(count)):
        return None
    check, reset = (blocks[target] for target in increment.term[4:])
    if reset.stmts != [Op("SetLocalVar", [Num(1), _integer(0)])] or reset.term != ("fallthrough", check.off):
        return None
    if check.stmts or check.term[:5] != ("if", "IfNotEqual", index, first, switch.off):
        return None
    if _returns(blocks[check.term[5]], 0):
        return destinations


@dataclass
class Portals:
    teleport: Function
    routes: dict
    fallback: int
    rotations: set

    def emit(self):
        multiple = any(len(route) > 1 for route in self.routes.values())
        lines = ["local portalExits = {"]
        for zone, route in self.routes.items():
            points = [f"{{x = {x}, y = {y}}}" for x, y in route]
            if not multiple:
                lines.append(f"    [{zone}] = {points[0]},")
            elif len(points) <= 3:
                lines.append(f"    [{zone}] = {{" + ", ".join(points) + "},")
            else:
                lines.append(f"    [{zone}] = {{")
                lines.extend("        " + ", ".join(group) + "," for group in _chunk_names(points))
                lines.append("    },")
        lines += ["}", "", "function EnterZone(zoneId, actorSlot)"]
        lookup = f"portalExits[zoneId] or portalExits[{self.fallback}]"
        if multiple:
            lines += [
                f"    local exits = {lookup}",
                "    local first = if #exits == 1 then 0 else engine.rand(0, #exits - 1)",
                "    for offset = 0, #exits - 1 do",
                "        local destination = exits[(first + offset) % #exits + 1]",
                "        if tryTeleport(actorSlot, destination.x, destination.y) == 1 then",
                "            break",
                "        end",
                "    end",
            ]
        else:
            lines += [
                f"    local destination = {lookup}",
                "    tryTeleport(actorSlot, destination.x, destination.y)",
            ]
        return lines + ["    return 0", "end", ""]


def recover_portals(graphs):
    enter = next((cfg for cfg in graphs if cfg.func.name == "EnterZone" and cfg.func.is_export), None)
    if enter is None or enter.func.var_count:
        return None
    if any(cfg.func.name in {"tryTeleport", "portalExits"} for cfg in graphs):
        return None
    entry = enter.blocks[enter.entry]
    if entry.stmts or entry.term[:2] != ("switch", _local(0)):
        return None
    helpers = {cfg.func.start: cfg for cfg in graphs if not cfg.func.is_export}
    action = Op("TeleportPlayerTo", [_local(0), _local(1), _local(2), _integer(0)])
    teleport = next((cfg.func for cfg in helpers.values() if not cfg.func.var_count
                     and cfg.func.name.startswith("fn_0x") and cfg.blocks[cfg.entry].term[:4] == ("if", "IfEqual", action, _integer(0))), None)
    if teleport is None:
        return None
    routes, rotations = {}, set()
    fallback = None
    for zone, target in entry.term[2]:
        if zone in routes:
            continue
        if target == entry.term[3]:
            fallback = zone
        arm = enter.blocks[target]
        if len(arm.stmts) != 1 or arm.term[0] != "goto" or not _returns(enter.blocks[arm.term[1]], 0):
            return None
        call = arm.stmts[0]
        point = _destination(call, teleport.start, _local(1))
        if point is not None:
            routes[zone] = [point]
            continue
        if not isinstance(call, Op) or call.name != "Call" or call.args[1:] != [_local(1)]:
            return None
        ref = call.args[0]
        if not isinstance(ref, FnRef) or ref.addr not in helpers:
            return None
        route = _exit_rotation(helpers[ref.addr], teleport.start)
        if route is None:
            return None
        rotations.add(ref.addr)
        routes[zone] = route
    if fallback is None:
        return None
    if any(cfg.func.is_export and cfg.func.start in rotations | {teleport.start} for cfg in graphs):
        return None
    for cfg in graphs:
        if cfg is not enter:
            for ins in cfg.func.instrs:
                if any(isinstance(expr, FnRef) and expr.addr in rotations for expr in expressions(ins.node)):
                    return None
    return Portals(teleport, routes, fallback, rotations)


ARGUMENT_ROLES = {
    "CreateImage": ("x", "y", "resource"),
    "CreateAnim": ("x", "y", "flags", "tracks"),
    "CreateMine": ("x", "y"),
    "CreateObstacle": ("left", "top", "right", "bottom"),
    "SetObstacleBounds": ("view", "left", "top", "right", "bottom"),
    "SetPosition": ("view", "x", "y"),
    "SetOrderAxis": ("view", "depthOffset"),
    "SetOpacity": ("view", "opacity"),
    "SetActive": ("view", "active"),
    "SetInsertMode": ("layer",),
    "EnableFireThrough": ("view", "fireThrough"),
    "SetImageMask": ("view", "maskResource"),
    "BindToSlot": ("view", "slot"),
    "InsertView": ("view",),
    "RemoveView": ("view", "release"),
    "ResortDepth": ("view",),
    "ShowView": ("view",),
    "HideView": ("view",),
    "InsertOpponent": ("color", "hits", "speedPercent", "weapon"),
    "DefineSimpleTraceArea": ("zoneId", "left", "top", "right", "bottom"),
    "DefineTraceArea": ("zoneId", "left", "top", "right", "bottom", "flags"),
    "TeleportPlayer": ("actorSlot",),
    "TeleportPlayerTo": ("actorSlot", "x", "y", "allowOccupied"),
    "GetSlot": ("slot",),
    "PlaySlotSound": ("sound", "slot"),
    "SetAnim": ("animation", "track", "flags"),
    "SeekAnim": ("animation", "frame"),
    "PlayAnim": ("animation", "looping"),
    "PauseAnim": ("animation",),
    "IsAnimationPlaying": ("animation",),
    "SetAnimStopFrame": ("animation", "stopFrame"),
    "RegisterTimer": ("timer", "delayMs", "flags"),
    "GetTimerData": ("timer",),
    "SetTimerData": ("timer", "timerData"),
    "SetTimerDelay": ("timer", "delayMs"),
    "ResumeTimer": ("timer",),
    "SuspendTimer": ("timer",),
    "ReleaseTimer": ("timer",),
    "StrmCreateMem": ("capacity", "growth"),
    "StrmDestroy": ("stream",),
    "StrmRead": ("stream", "byteCount"),
    "StrmWrite": ("stream", None, "byteCount"),
    "StrmSeek": ("stream", "offset"),
    "StrmSetSize": ("stream", "size"),
    "StrmGetPos": ("stream",),
    "StrmGetSize": ("stream",),
    "StrmSend": ("stream",),
    "SetCommStrm": ("stream",),
    "CollectionCount": ("collection",),
    "CollectionResize": ("collection", "size", "release"),
    "CollectionGet": ("collection", "index"),
    "CollectionSet": ("collection", "index", "item"),
    "CollectionRemove": ("collection", "index", "count", "release"),
    "CollectionInsert": ("collection", "index", "item"),
    "FreeObject": ("object",),
    "FireShot": ("x", "y", "direction", "shooterSlot", "flags"),
    "FireShotEx": ("x", "y", "direction", "shooterSlot", "flags", "frames"),
}


def _slot(node):
    if isinstance(node, Op) and node.name == "GetLocalVar":
        return node.args[0].value


def _available_name(stem, used):
    name = stem
    suffix = 2
    while name in used:
        name = f"{stem}{suffix}"
        suffix += 1
    used.add(name)
    return name


def _helper_role(ops):
    names = {node.name for node in ops if isinstance(node, Op)}
    if "InsertView" in names:
        if any(isinstance(node, Anim) for node in ops):
            for node in ops:
                if isinstance(node, Op) and node.name == "BindToSlot":
                    view, slot = node.args
                    index = _literal(slot)
                    if index is not None and 0 <= index < 255 and not any(
                        isinstance(arg, Op) and arg.name == "CreateObstacle" for arg in expressions(view)
                    ):
                        return f"placeSceneryAtSlot{index}"
            return "placeAnimatedScenery"
        if "CreateImage" in names:
            return "placeScenery"
        if "CreateMine" in names:
            return "placeMines"
        return "placeObstacles" if "CreateObstacle" in names else "insertView"
    for action, role in (
        ("TeleportPlayerTo", "teleportActor"), ("TeleportPlayer", "teleportActor"),
        ("InsertOpponent", "spawnOpponent"), ("FireShot", "fireShot"),
        ("FireShotEx", "fireShot"), ("SetTimerData", "scheduleEvent"),
        ("SeekAnim", "advanceAnimation"), ("SetAnim", "changeTrack"),
        ("PlayAnim", "playAnimation"), ("SetPosition", "positionView"),
        ("ResumeTimer", "restartTimer"), ("PlaySlotSound", "playSound"),
        ("StrmSend", "sendMessage"), ("RegisterTimer", "scheduleTimer"),
        ("StrmRead", "readMessage"), ("SetCommStrm", "registerStream"),
        ("DefineTraceArea", "defineZone"), ("DefineSimpleTraceArea", "defineZone"),
        ("CollectionInsert", "insertItem"), ("CollectionRemove", "removeItems"),
        ("CollectionSet", "replaceItem"), ("CollectionResize", "resizeCollection"),
        ("SetTimerDelay", "setTimerDelay"), ("ReleaseTimer", "releaseTimer"),
        ("SuspendTimer", "suspendTimer"), ("PauseAnim", "pauseAnimation"),
        ("RemoveView", "removeView"), ("SetActive", "setViewActive"),
        ("SetOpacity", "setViewOpacity"), ("BindToSlot", "bindView"),
        ("StrmWrite", "writeMessage"), ("StrmDestroy", "closeStream"),
    ):
        if action in names:
            return role
    if "ShowView" in names and "HideView" in names:
        return "updateVisibility"
    if "ShowView" in names or "HideView" in names:
        return "showView" if "ShowView" in names else "hideView"
    if "Call" in names:
        return "dispatchEvent" if any(isinstance(node, Sw) for node in ops) else "tryAction"
    if "CollectionGet" in names:
        return "getItem"
    if "CollectionCount" in names:
        return "countItems"
    if "IsAnimationPlaying" in names:
        return "isAnimationPlaying"
    if "GetGlobalVar" in names:
        return "checkState"


@dataclass
class RoleHints:
    function: Function
    inputs: set = field(default_factory=set)
    uses: set = field(default_factory=set)


def _propagate_roles(links, reused):
    changed = True
    while changed:
        candidates = {}
        for caller, src, callee, dst in links:
            if src in caller.slot_names and dst not in callee.slot_names:
                if (id(caller), src) in reused:
                    continue
                role = caller.slot_names[src]
                if role in ("previousFrame", "currentFrame"):
                    role = "frame"
                hints = candidates.setdefault((id(callee), dst), RoleHints(callee))
                hints.inputs.add(role)
            elif dst in callee.slot_names and src not in caller.slot_names:
                hints = candidates.setdefault((id(caller), src), RoleHints(caller))
                hints.uses.add(callee.slot_names[dst])
        changed = False
        for (_, index), hints in candidates.items():
            labels = hints.inputs or hints.uses
            if len(labels) == 1:
                hints.function.slot_names[index] = labels.pop()
                changed = True


def _name_frame_changes(fn, nodes):
    writes = set()
    frames = {_slot(node.args[1]) for node in nodes if isinstance(node, Op) and node.name == "SeekAnim"}
    if not frames:
        return writes
    for first, change, second in zip(fn.instrs, fn.instrs[1:], fn.instrs[2:]):
        before, step, after = first.node, change.node, second.node
        if not all(isinstance(node, Op) and node.name == "SetLocalVar" for node in (before, after)):
            continue
        previous, current = before.args[0].value, after.args[0].value
        if previous == current or frames.isdisjoint((previous, current)):
            continue
        frame = before.args[1]
        if frame != after.args[1] or not isinstance(frame, Op) or frame.name != "Div":
            continue
        counter, interval = frame.args
        if not isinstance(counter, Op) or counter.name != "GetGlobalVar" or not _literal(interval):
            continue
        if step == Op("SetGlobalVar", [counter.args[0], Op("Add", [counter, _integer(1)])]):
            fn.slot_names.setdefault(previous, "previousFrame")
            fn.slot_names.setdefault(current, "currentFrame")
            writes.update((id(before), id(after)))
    return writes


def recover_names(graphs):
    funcs = [cfg.func for cfg in graphs]
    helpers = {fn.start: fn for fn in funcs if not fn.is_export}
    reserved = {fn.name for fn in funcs} | {name for fn in funcs for name in fn.params}
    links = []
    comparisons = []
    fallbacks = []
    selections = []
    reused = set()
    stems = {}
    reads = set()
    for fn in funcs:
        roles = fn.slot_names
        roles.update(enumerate(fn.params, fn.var_count))
        nodes = [node for ins in fn.instrs for node in expressions(ins.node)]
        writes = {}
        frame_writes = _name_frame_changes(fn, nodes)
        if fn.name == f"fn_0x{fn.start:04x}":
            stems[fn.start] = _helper_role(nodes)
        for node in nodes:
            if isinstance(node, Anim):
                args = (node.x, node.y)
                labels = ("x", "y")
            elif isinstance(node, Sw):
                if _slot(node.scrut) is not None:
                    label = "exitIndex" if stems.get(fn.start) == "teleportActor" else "choice"
                    roles.setdefault(_slot(node.scrut), label)
                continue
            elif isinstance(node, Op):
                args = node.args
                labels = ARGUMENT_ROLES.get(node.name, ())
                if node.name == "Call" and args and isinstance(args[0], FnRef):
                    target = helpers.get(args[0].addr)
                    if target:
                        for pos, arg in enumerate(args[1:], target.var_count):
                            if _slot(arg) is not None:
                                links.append((fn, _slot(arg), target, pos))
                            elif isinstance(arg, Op) and arg.name == "GetTimerData":
                                target.slot_names.setdefault(pos, "timerData")
                if node.name in ("IfEqual", "IfNotEqual"):
                    comparisons.append((fn, args[0], args[1]))
                if node.name in ("SetTimerData", "StrmWrite"):
                    payload = args[1]
                    if isinstance(payload, Op) and payload.name == "Add":
                        payload = payload.args[0]
                    if _slot(payload) is not None:
                        hint = "payload" if node.name == "StrmWrite" and payload is args[1] else "eventId"
                        fallbacks.append((fn, _slot(payload), hint))
                if node.name == "SetLocalVar":
                    index, value = args
                    writes.setdefault(index.value, []).append(node)
                    if isinstance(value, Anim):
                        roles.setdefault(index.value, "animation")
                    elif isinstance(value, Op) and value.name in ("CreateImage", "SetOrderAxis"):
                        roles.setdefault(index.value, "view")
                    elif isinstance(value, Op) and value.name == "StrmRead" and fn.name == "Receive":
                        reads.add(index.value)
                    elif isinstance(value, Op):
                        role = {
                            "RegisterTimer": "timer", "StrmCreateMem": "stream",
                            "GetTimerData": "timerData", "NewCollection": "collection",
                            "GetSlot": "view", "CreateObstacle": "obstacle", "CreateMine": "mine",
                        }.get(value.name)
                        if role:
                            fallbacks.append((fn, index.value, role))
            else:
                continue
            for arg, label in zip(args, labels):
                if label is None:
                    continue
                if label in ("x", "y", "left", "right", "top", "bottom") and isinstance(arg, Op):
                    if arg.name in ("Add", "Sub") and _literal(arg.args[1]) is not None:
                        arg = arg.args[0]
                    elif arg.name == "Add" and _literal(arg.args[0]) is not None:
                        arg = arg.args[1]
                index = _slot(arg)
                if index is not None:
                    if label in ("view", "object", "collection", "item"):
                        fallbacks.append((fn, index, label))
                    elif label in ("x", "y") and roles.get(index) in ("left", "right", "top", "bottom"):
                        roles[index] = label
                    elif {label, roles.get(index)} == {"left", "right"}:
                        roles[index] = "x"
                    elif {label, roles.get(index)} == {"top", "bottom"}:
                        roles[index] = "y"
                    else:
                        roles.setdefault(index, label)
        for index, stores in writes.items():
            if len(stores) < 2 or all(id(store) in frame_writes for store in stores):
                continue
            reused.add((id(fn), index))
            sources = {_slot(store.args[1]) for store in stores}
            if (index < fn.var_count and len(sources) > 1 and None not in sources
                    and min(sources) >= fn.var_count and sources.isdisjoint(writes)):
                selections.append((fn, index, sources))

    for caller, src, callee, dst in links:
        if stems.get(callee.start) == "teleportActor" and stems.get(caller.start) == "sendMessage":
            stems[caller.start] = "tryTeleport"
        if caller.name == "Hit" and caller.slot_names.get(src) == "victim" and dst == callee.var_count:
            stems[callee.start] = "handleHit"
            if not callee.params:
                callee.slot_names[dst] = "victim"
    _propagate_roles(links, reused)
    for fn, a, b in comparisons:
        left, right = _slot(a), _slot(b)
        if left is None:
            continue
        if right is not None:
            label = fn.slot_names.setdefault(left, "value")
            prefix = "other" if right < fn.var_count else "expected"
            fn.slot_names.setdefault(right, prefix + label[0].upper() + label[1:])
        elif fn.name == "Receive" and left in reads:
            fn.slot_names.setdefault(left, "message")
        elif left >= fn.var_count and _literal(b) in (0, 1):
            fn.slot_names.setdefault(left, "mode")
    _propagate_roles(links, reused)
    for fn, index, sources in selections:
        labels = {fn.slot_names.get(src) for src in sources}
        if None not in labels and len(labels) == 1:
            role = labels.pop()
            fn.slot_names.setdefault(index, "selected" + role[0].upper() + role[1:])
    for fn, index, hint in fallbacks:
        fn.slot_names.setdefault(index, hint)
    _propagate_roles(links, reused)
    for fn in funcs:
        if fn.name == f"fn_0x{fn.start:04x}" and stems.get(fn.start):
            fn.name = _available_name(stems[fn.start], reserved)
    function_names = {fn.name for fn in funcs}
    for fn in funcs:
        used = set(fn.params) | function_names
        for index, stem in sorted(fn.slot_names.items()):
            if not fn.var_count <= index < fn.var_count + len(fn.params):
                fn.slot_names[index] = _available_name(stem, used)


def order_helpers(graphs):
    helpers = {cfg.func.start: cfg for cfg in graphs if not cfg.func.is_export}
    if len(helpers) != sum(not cfg.func.is_export for cfg in graphs):
        return graphs, [cfg.func.name for cfg in graphs if not cfg.func.is_export]
    calls = {
        start: [
            node.addr for ins in cfg.func.instrs for node in expressions(ins.node)
            if isinstance(node, FnRef) and node.addr in helpers and node.addr != start
        ]
        for start, cfg in helpers.items()
    }
    try:
        ordered = [helpers[start] for start in TopologicalSorter(calls).static_order()]
    except CycleError:
        return graphs, [cfg.func.name for cfg in helpers.values()]
    return ordered + [cfg for cfg in graphs if cfg.func.is_export], []


PLACEMENTS = {
    ("CreateObstacle",): "block",
    ("CreateMine",): "placeMine",
    ("CreateImage",): "placeImage",
    ("CreateObstacle", "BindToSlot"): "placeBoundObstacle",
    ("CreateObstacle", "SetPosition"): "placeOffsetObstacle",
    ("CreateImage", "SetOrderAxis"): "placeDepthImage",
    ("CreateAnim", "BindToSlot"): "placeBoundAnimation",
    ("CreateAnim", "BindToSlot", "SetOrderAxis"): "placeDepthAnimation",
}


def _placement(node):
    if not isinstance(node, Op) or node.name != "InsertView" or len(node.args) != 1:
        return None
    view = node.args[0]
    modifiers = []
    while isinstance(view, Op) and view.name in ("BindToSlot", "SetPosition", "SetOrderAxis"):
        if len(view.args) != len(ARGUMENT_ROLES[view.name]):
            return None
        if any(_literal(arg) is None and _slot(arg) is None for arg in view.args[1:]):
            return None
        modifiers.append(view)
        view = view.args[0]
    if isinstance(view, Anim):
        if _literal(view.x) is None or _literal(view.y) is None:
            return None
        tracks = Op("__list__", [Num(track & 0xffffffff) for track in view.tracks])
        view = Op("CreateAnim", [view.x, view.y, Num(view.flags), tracks])
    elif (not isinstance(view, Op) or view.name not in ("CreateImage", "CreateObstacle", "CreateMine")
          or len(view.args) != len(ARGUMENT_ROLES[view.name])
          or any(_literal(arg) is None for arg in view.args)):
        return None
    modifiers.reverse()
    steps = (view.name, *(step.name for step in modifiers))
    if steps in PLACEMENTS:
        args = view.args + [arg for step in modifiers for arg in step.args[1:]]
        return Op(PLACEMENTS[steps], args)


def _placement_helper(steps, name):
    create, *modifiers = steps
    params = list(ARGUMENT_ROLES[create])
    constructor = f"engine.{_snake(create)}({', '.join(params)})"
    if not modifiers:
        body = [f"engine.insert_view({constructor})"]
    else:
        body = [f"local view = {constructor}"]
        for operation in modifiers:
            args = ARGUMENT_ROLES[operation]
            params.extend(args[1:])
            body.append(f"engine.{_snake(operation)}({', '.join(args)})")
        body.append("engine.insert_view(view)")
    return [f"local function {name}({', '.join(params)})", *_indent(body), "end", ""]


def _slot_playback(node):
    if not isinstance(node, Op) or node.name != "PlayAnim" or len(node.args) != 2:
        return None
    view, repeat = node.args
    if not isinstance(view, Op) or view.name != "GetSlot" or len(view.args) != 1:
        return None
    slot, looping = _literal(view.args[0]), _literal(repeat)
    if slot is not None and 0 <= slot < 128 and looping is not None:
        return slot, looping


def _packet_fields(stmts, slot):
    if len(stmts) < 4 or not isinstance(stmts[0], Op) or stmts[0].name != "StrmSetSize":
        return None
    stream = Op("GetGlobalVar", [Num(slot)])
    if stmts[0].args != [stream, _integer(0)] or stmts[3] != Op("StrmSend", [stream]):
        return None
    fields = []
    for write in stmts[1:3]:
        if not isinstance(write, Op) or write.name != "StrmWrite" or len(write.args) != 3:
            return None
        if write.args[0] != stream or write.args[2] != _integer(1):
            return None
        value = write.args[1]
        terms = value.args if isinstance(value, Op) and value.name == "Add" else [value]
        if not all(_literal(term) is not None or _slot(term) is not None for term in terms):
            return None
        fields.append(value)
    return fields


def _nonnegative_bound(node):
    value = _literal(node)
    if value is not None and 0 <= value <= 2147483647:
        return value
    if not isinstance(node, Op) or len(node.args) != 2:
        return None
    if node.name == "Rand":
        low, high = map(_literal, node.args)
        if (low is not None and high is not None and 0 <= low <= high <= 2147483647
                and (high - low + 1) * 32767 <= 2147483647):
            return high
    if node.name in ("Mul", "Add"):
        left, right = map(_nonnegative_bound, node.args)
        if left is not None and right is not None:
            bound = left * right if node.name == "Mul" else left + right
            if bound <= 2147483647:
                return bound


DESCRIPTION_FIELDS = {0: "TITLE", 1: "VERSION", 2: "GUID"}


def _describes_level(fn):
    if not fn.is_export or fn.name != "Describe":
        return False
    fields = set()
    for ins in fn.instrs:
        for node in expressions(ins.node):
            if not isinstance(node, Op) or node.name != "SetGlobalVar":
                continue
            slot, value = node.args
            index = _literal(slot)
            if index not in DESCRIPTION_FIELDS:
                continue
            expected = "IntConst" if index == 1 else "StrConst"
            if not isinstance(value, Op) or value.name != expected:
                return False
            fields.add(index)
    return fields == DESCRIPTION_FIELDS.keys()


class Emitter:
    """Per-script emitter; holds the fn-address -> Lua-name map."""

    def __init__(self, funcs):
        self.fn_names = {fn.start: fn.name for fn in reversed(funcs)}
        self.exports = {fn.export_index: fn.name for fn in funcs if fn.is_export}
        self.helpers = set()
        self.placements = {}
        streams = set()
        for fn in funcs:
            for ins in fn.instrs:
                view = _placement(ins.node)
                if view:
                    self.placements[view.name] = self.placements.get(view.name, 0) + 1
                node = ins.node
                if isinstance(node, Op) and node.name == "SetCommStrm" and node.args:
                    stream = node.args[0]
                    if isinstance(stream, Op) and stream.name == "GetGlobalVar":
                        streams.add(_literal(stream.args[0]))
        self.reserved = {fn.name for fn in funcs} | {p for fn in funcs for p in fn.params}
        self.release_detached = _available_name("releaseDetached", self.reserved)
        self.before_update = _available_name("beforeUpdate", self.reserved)
        self.stream = streams.pop() if len(streams) == 1 and "NETWORK_STREAM" not in self.reserved else None
        self.packets = {}

    def find_packets(self, graphs):
        if self.stream is None or "sendByteMessage" in self.reserved:
            return
        for cfg in graphs:
            for block in cfg.blocks.values():
                for i, stmt in enumerate(block.stmts):
                    fields = _packet_fields(block.stmts[i:i + 4], self.stream)
                    if fields:
                        self.packets[id(stmt)] = fields
        if len(self.packets) < 2:
            self.packets.clear()

    def fname(self, addr: int) -> str:
        n = self.fn_names.get(addr)
        if n is None:
            raise ValueError(f"unresolved fn@{addr:#x}")
        return n

    def expr(self, node, fn: "FnEmit") -> str:
        if isinstance(node, Num):
            return str(node.value)
        if isinstance(node, Str):
            literal = json.dumps(node.value, ensure_ascii=False)
            return re.sub(r"\\(?:\\|u00([0-9a-f]{2}))",
                          lambda m: f"\\{int(m[1], 16):03}" if m[1] else m[0], literal)
        if isinstance(node, FnRef):
            return self.fname(node.addr)
        if isinstance(node, Sw):
            if node.name == "Select":
                entries = ", ".join(f"[{key}] = {value}" for key, value in dict(node.cases).items())
                return f"(({{{entries}}})[{self.expr(node.scrut, fn)}] or -1)"
            if not node.cases:
                return self.expr(node.scrut, fn)
        if isinstance(node, Anim):
            tracks = "{" + ", ".join(str(track & 0xffffffff) for track in node.tracks) + "}"
            return (f"engine.create_anim({self.expr(node.x, fn)}, "
                    f"{self.expr(node.y, fn)}, {node.flags}, {tracks})")
        if isinstance(node, Op):
            return self._op(node, fn)
        raise ValueError(f"cannot emit {node!r}")

    def _op(self, node: Op, fn: "FnEmit") -> str:
        name, args = node.name, node.args
        E = lambda a: self.expr(a, fn)
        if name in ("IntConst", "StrConst"):
            return E(args[0])
        if name == "Export":
            index = args[0].value
            if index not in self.exports:
                raise ValueError(f"unresolved export#{index}")
            return self.exports[index]
        if name == "__list__":
            return "{" + ", ".join(E(a) for a in args) + "}"
        if name == "Rand":
            return f"engine.rand({E(args[0])}, {E(args[1])})"
        if name == "RemoveView" and _literal(args[1]) is None:
            self.helpers.add("releaseDetached")
            return f"{self.release_detached}(engine.remove_view({E(args[0])}, 0), {E(args[1])})"
        if name in ("Mul", "Add") and _nonnegative_bound(node) is not None:
            left, right = map(E, args)
            return f"{left} * {right}" if name == "Mul" else f"({left} + {right})"
        if name in ("Add", "Sub"):
            self.helpers.add("signed")
            op = "+" if name == "Add" else "-"
            lhs, rhs = E(args[0]), E(args[1])
            if rhs.startswith("-"):
                op, rhs = ("-" if op == "+" else "+"), rhs[1:]
            return f"signed({lhs} {op} {rhs})"
        if name == "Mul":
            self.helpers.update(("signed", "multiply"))
            return f"multiply({E(args[0])}, {E(args[1])})"
        if name == "Div":
            self.helpers.add("divide")
            return f"divide({E(args[0])}, {E(args[1])})"
        if name == "Min":
            return f"math.min({E(args[0])}, {E(args[1])})"
        if name == "Max":
            return f"math.max({E(args[0])}, {E(args[1])})"
        if name == "Clamp":
            self.helpers.add("clamp")
            return f"clamp({E(args[0])}, {E(args[1])}, {E(args[2])})"
        if name == "Negate":
            self.helpers.add("signed")
            return f"signed(-({E(args[0])}))"
        if name == "Not":
            self.helpers.add("signed")
            return f"signed(bit32.bnot({E(args[0])}))"
        if name in ("And", "Or", "ShiftLeft", "ShiftRight"):
            fnmap = {"And": "band", "Or": "bor", "ShiftLeft": "lshift", "ShiftRight": "rshift"}
            rhs = E(args[1])
            literal = _literal(args[1])
            if name.startswith("Shift"):
                rhs = str(literal % 32) if literal is not None else f"({rhs} % 32)"
            result = f"bit32.{fnmap[name]}({E(args[0])}, {rhs})"
            if literal is not None and (
                (name == "And" and 0 <= literal < 1 << 31)
                or (name == "ShiftRight" and literal % 32 != 0)
            ):
                return result
            self.helpers.add("signed")
            return f"signed({result})"
        if name == "SetInsertMode" and len(args) == 1:
            layer = _literal(args[0])
            if layer in (0, 1, 2) and self.reserved.isdisjoint({"BACKGROUND", "DEPTH", "FOREGROUND"}):
                self.helpers.add("layers")
                return "engine.set_insert_mode(" + ("BACKGROUND", "DEPTH", "FOREGROUND")[layer] + ")"
        if name in ("GetGlobalVar", "SetGlobalVar"):
            index = _literal(args[0])
            slot = E(args[0])
            if (fn.description and index in DESCRIPTION_FIELDS
                    and self.reserved.isdisjoint(DESCRIPTION_FIELDS.values())):
                self.helpers.add("description")
                slot = DESCRIPTION_FIELDS[index]
            elif self.stream is not None and index == self.stream:
                slot = "NETWORK_STREAM"
            if name == "GetGlobalVar":
                return f"engine.get_global({slot})"
            return f"engine.set_global({slot}, {E(args[1])})"
        if name == "GetLocalVar":
            if fn.dynamic_argument(args[0].value):
                self.helpers.add("readArgument")
                return f"readArgument(args, {args[0].value - fn.var_count})"
            local = fn.local_ref(args[0].value)
            if id(node) in fn.captured_reads:
                self.helpers.add("beforeUpdate")
                return f"{self.before_update}({local})"
            return local
        if name == "SetLocalVar":
            if fn.dynamic_argument(args[0].value):
                self.helpers.add("writeArgument")
                return f"writeArgument(args, {args[0].value - fn.var_count}, {E(args[1])})"
            local = fn.local_ref(args[0].value)
            return f"(function() {local} = {E(args[1])} return {local} end)()"
        if name == "ArgCount":
            return "argCount"
        if name == "GetArg":
            self.helpers.add("readArgument")
            return f"readArgument(args, {E(args[0])})"
        if name == "Call":
            tgt = E(args[0])
            rest = ", ".join(E(a) for a in args[1:])
            if rest and fn.frame_size + len(args) > LUAU_LOCAL_LIMIT:
                rest = "table.unpack({" + rest + "})"
            return f"{tgt}({rest})"
        if name == "StrDup":
            return f"({E(args[0])})"
        if name == "StrFree":
            self.helpers.add("releaseString")
            return f"releaseString({E(args[0])})"
        if name in ("StrLen", "StrCharAt"):
            self.helpers.add("wideString")
            return "wideString(" + ", ".join(E(a) for a in args) + ")"
        if name not in OPCODES:
            raise ValueError(f"unknown opcode {name}")
        return f"engine.{_snake(name)}(" + ", ".join(E(a) for a in args) + ")"

    def expr_stmt(self, node, fn):
        view = _placement(node)
        if view and self.placements.get(view.name, 0) >= 3:
            if view.name not in self.reserved:
                self.helpers.add(view.name)
                return view.name + "(" + ", ".join(self.expr(arg, fn) for arg in view.args) + ")"
        if isinstance(node, Op) and node.name == "SetLocalVar":
            index = node.args[0].value
            if fn.dynamic_argument(index):
                return self.expr(node, fn)
            prefix = "local " if fn.inline.get(index) is node else ""
            return f"{prefix}{fn.local_ref(index)} = {self.expr(node.args[1], fn)}"
        result = self.expr(node, fn)
        if isinstance(node, Op) and node.name == "Mul" and _nonnegative_bound(node) is not None:
            return "local _ = " + result
        if not re.match(r"^[A-Za-z_]\w*(?:\.\w+)?\(", result):
            return "local _ = " + result
        return result

    def cond(self, opname, a, b, fn, invert=False) -> str:
        op = IF_OPS[opname]
        if invert:
            op = _INV_OP[op]
        left, right = self.expr(a, fn), self.expr(b, fn)
        if (fn.description and left == "language" and _literal(b) == 1
                and op in ("==", "~=") and "CZECH" not in self.reserved):
            self.helpers.add("czech")
            right = "CZECH"
        return f"{left} {op} {right}"


# --------------------------------------------------------------------------
# Per-function structuring + emission
# --------------------------------------------------------------------------
def _indent(lines, n=1):
    pad = "    " * n
    return [pad + l if l else l for l in lines]


class FnEmit:
    """Resolves local/parameter references for one function."""

    def __init__(self, cfg: CFG, param_names: list, varargs=False):
        self.var_count = cfg.func.var_count
        self.description = _describes_level(cfg.func)
        self.param_names = param_names
        self.varargs = varargs
        arguments = 2 if varargs else len(param_names)
        self.indexed_locals = self.var_count + arguments >= LUAU_LOCAL_LIMIT
        self.frame_size = (1 if self.indexed_locals else self.var_count) + arguments
        self.names = dict(cfg.func.slot_names)
        self.inline = {}
        self.captured_reads = set()
        for ins in cfg.func.instrs:
            reads = {}
            for node in expressions(ins.node):
                if isinstance(node, Op) and node.name == "GetLocalVar":
                    reads.setdefault(node.args[0].value, []).append(id(node))
                elif isinstance(node, Op) and node.name == "SetLocalVar":
                    self.captured_reads.update(reads.pop(node.args[0].value, ()))
        if not self.var_count or self.indexed_locals:
            return

        uses = {}
        for block in cfg.blocks.values():
            for i, stmt in enumerate([*block.stmts, *block.term]):
                for node in expressions(stmt):
                    if isinstance(node, Op) and node.name in ("GetLocalVar", "SetLocalVar"):
                        uses.setdefault(node.args[0].value, []).append((block.off, i, node))
        for index, sites in uses.items():
            off, first, node = sites[0]
            block = cfg.blocks[off]
            if (index < self.var_count and node.name == "SetLocalVar"
                    and first < len(block.stmts) and block.stmts[first] is node
                    and all(b == off and i > first for b, i, _ in sites[1:])):
                self.inline[index] = node

    def dynamic_argument(self, idx: int) -> bool:
        return self.varargs and idx >= self.var_count

    def local_ref(self, idx: int) -> str:
        if idx < self.var_count:
            if self.indexed_locals:
                return f"locals[{idx + 1}]"
            return self.names.get(idx, f"local{idx}")
        pos = idx - self.var_count
        if 0 <= pos < len(self.param_names):
            return self.param_names[pos]
        return f"p{pos}"


def _is_return_block(blk: Block) -> bool:
    return blk.term[0] == "return"


def _common_return(bodies):
    if not bodies or not bodies[0] or not re.fullmatch(r"return -?\d+", bodies[0][-1]):
        return None
    result = bodies[0][-1]
    return result if all(body and body[-1] == result for body in bodies) else None


def _branch_tests(cfg, pred, off):
    term = cfg.blocks[off].term
    hit, miss = term[4:]
    for shared, pending in ((hit, miss), (miss, hit)):
        tests = [(term[1:4], shared == miss)]
        previous = off
        while pending != shared and pending != cfg.entry and pred[pending] == {previous}:
            block = cfg.blocks[pending]
            if block.stmts or block.term[0] != "if":
                break
            yes, no = block.term[4:]
            if yes == no or shared not in (yes, no):
                break
            tests.append((block.term[1:4], no == shared))
            previous, pending = pending, yes if no == shared else no
        if len(tests) > 1:
            return tests, shared, pending
    return [(term[1:4], False)], hit, miss


def _needs_dispatch(blocks, succ, dom, loops):
    for loop in loops.values():
        exits = {s for n in loop for s in succ[n] if s not in loop and not _is_return_block(blocks[s])}
        if len(exits) > 1:
            return True
    forward = {n: [s for s in targets if s not in dom[n]] for n, targets in succ.items()}
    try:
        TopologicalSorter(forward).prepare()
    except CycleError:
        return True
    return False


def _dispatch_loop(cfg, em, fnem, statements):
    used = em.reserved | set(fnem.names.values()) | set(fnem.param_names)
    step = _available_name("step", used)
    choice = _available_name("choice", used)
    numbers = {off: index for index, off in enumerate(cfg.order, 1)}
    out = [f"local {step} = {numbers[cfg.entry]}", "while true do"]
    for off, number in numbers.items():
        block = cfg.blocks[off]
        body = statements(block)
        kind, *args = block.term
        if kind == "return":
            body.append("return " + em.expr(args[0], fnem))
        elif kind == "if":
            op, lhs, rhs, hit, miss = args
            test = em.cond(op, lhs, rhs, fnem)
            body.append(f"{step} = if {test} then {numbers[hit]} else {numbers[miss]}")
        elif kind == "switch":
            selector, cases, default = args
            body.append(f"local {choice} = {em.expr(selector, fnem)}")
            targets = {}
            for value, target in cases:
                targets.setdefault(value, numbers[target])
            for i, (value, target) in enumerate(targets.items()):
                body.append(f"{'elseif' if i else 'if'} {choice} == {value} then")
                body.append(f"    {step} = {target}")
            body.extend(["else", f"    {step} = {numbers[default]}", "end"])
        else:
            body.append(f"{step} = {numbers[args[0]]}")
        out.append(f"    {'if' if number == 1 else 'elseif'} {step} == {number} then")
        out += _indent(body, 2)
    return out + ["    end", "end"]


def structure_function(cfg: CFG, em: Emitter, fnem: FnEmit) -> list:
    """Return the Luau body lines (un-indented) for one function."""
    blocks = cfg.blocks
    succ = _build_succ(cfg)
    idom, dom = _idoms(cfg.entry, succ)
    loops = _natural_loops(cfg, succ, idom, dom)

    def stmts(blk):
        out = []
        index = 0
        while index < len(blk.stmts):
            s = blk.stmts[index]
            fields = em.packets.get(id(s))
            if fields:
                out.append("sendByteMessage(" + ", ".join(em.expr(field, fnem) for field in fields) + ")")
                index += 4
                continue
            playback = _slot_playback(s)
            if playback:
                first, looping = playback
                count = 1
                while index + count < len(blk.stmts):
                    if _slot_playback(blk.stmts[index + count]) != (first + count, looping):
                        break
                    count += 1
                if count >= 3:
                    slot = _available_name("slot", set(fnem.names.values()) | set(fnem.param_names))
                    out += [
                        f"for {slot} = {first}, {first + count - 1} do",
                        f"    engine.play_anim(engine.get_slot({slot}), {looping})",
                        "end",
                    ]
                    index += count
                    continue
            if isinstance(s, Op) and s.name == "SetInsertMode" and out and not out[-1].startswith("engine.set_insert_mode("):
                out.append("")
            out.append(em.expr_stmt(s, fnem))
            index += 1
        return out

    if _needs_dispatch(blocks, succ, dom, loops):
        return _dispatch_loop(cfg, em, fnem, stmts)

    pred = _preds(succ)
    pidom = _post_idoms(succ)
    loop_headers = set(loops)
    loop_joins = {}
    for header, body in loops.items():
        iteration = {n: [s for s in succ[n] if s in body and s != header] for n in body}
        loop_joins[header] = _post_idoms(iteration)

    def continuation(off, loopctx):
        join = pidom.get(off, EXIT)
        if loopctx is not None and join == EXIT:
            join = loop_joins[loopctx[0]].get(off, EXIT)
        return None if join == EXIT else join

    def emit_region(off, stop, loopctx, is_body_root=False):
        lines = []
        first = True
        while True:
            if off is None or off == stop:
                return lines, True
            if loopctx is not None and off == loopctx[1]:  # loop exit
                lines.append("break")
                return lines, False
            if loopctx is not None and off == loopctx[0] and not (is_body_root and first):
                lines.append("continue")
                return lines, False
            if off in loop_headers and (loopctx is None or loopctx[0] != off):
                lp, fell = emit_loop(off, stop, loopctx)
                lines += lp
                return lines, fell
            blk = blocks[off]
            lines += stmts(blk)
            first = False
            t = blk.term
            kind = t[0]
            if kind == "return":
                lines.append("return " + em.expr(t[1], fnem))
                return lines, False
            if kind in ("goto", "fallthrough"):
                off = t[1]
                continue
            if kind == "if":
                if loopctx is None:
                    tests, then_off, else_off = _branch_tests(cfg, pred, off)
                else:
                    tests, then_off, else_off = [(t[1:4], False)], t[4], t[5]

                def guard(invert=False):
                    terms = [em.cond(*test, fnem, invert=negate != invert) for test, negate in tests]
                    operator = "and" if invert else "or"
                    line = "if " + f" {operator} ".join(terms) + " then"
                    if len(line) <= 100 or len(terms) == 1:
                        return [line]
                    lines = ["if " + terms[0]] + [f"    {operator} {term}" for term in terms[1:]]
                    lines[-1] += " then"
                    return lines

                joinp = continuation(off, loopctx)
                then_lines, then_fell = emit_region(then_off, joinp, loopctx)
                else_lines, else_fell = emit_region(else_off, joinp, loopctx)
                result = _common_return([then_lines, else_lines])
                if result and len(then_lines) > 1 and len(else_lines) > 1:
                    lines += guard()
                    lines += _indent(then_lines[:-1])
                    lines.append("else")
                    lines += _indent(else_lines[:-1])
                    lines += ["end", result]
                    return lines, False
                # Guard idiom: a branch that always exits (return/break/continue)
                # need not nest the other; continue inline.
                if not then_fell and joinp is None and else_lines:
                    lines += guard()
                    lines += _indent(then_lines)
                    lines.append("end")
                    if stop is None:
                        return lines + else_lines, else_fell
                    off = else_off
                    continue
                if not else_fell and joinp is None and then_lines:
                    lines += guard(invert=True)
                    lines += _indent(else_lines)
                    lines.append("end")
                    if stop is None:
                        return lines + then_lines, then_fell
                    off = then_off
                    continue
                if not else_lines:
                    lines += guard()
                    lines += _indent(then_lines)
                    lines.append("end")
                elif not then_lines:
                    lines += guard(invert=True)
                    lines += _indent(else_lines)
                    lines.append("end")
                else:
                    lines += guard()
                    lines += _indent(then_lines)
                    lines.append("else")
                    lines += _indent(else_lines)
                    lines.append("end")
                if joinp is None:
                    return lines, False
                off = joinp
                continue
            if kind == "switch":
                _, scrut, cases, nxt = t
                joinp = continuation(off, loopctx)
                tmp = em.expr(scrut, fnem)
                if not tmp.isidentifier():
                    label = "message" if isinstance(scrut, Op) and scrut.name == "StrmRead" else "choice"
                    used = em.reserved | set(fnem.names.values()) | set(fnem.param_names)
                    variable = _available_name(label, used)
                    lines.append(f"local {variable} = {tmp}")
                    tmp = variable
                arms = []
                seen = set()
                for val, tgt in cases:
                    if val in seen:
                        continue
                    seen.add(val)
                    if tgt == nxt:
                        continue
                    arms.append((val, *emit_region(tgt, joinp, loopctx)))
                default, falls_through = emit_region(nxt, joinp, loopctx)
                groups = {}
                result = _common_return([default] + [body for _, body, _ in arms])
                for val, body, fell in arms:
                    falls_through |= fell
                    if body != default:
                        groups.setdefault(tuple(body), []).append(val)
                if result:
                    default = default[:-1]
                for index, (body, values) in enumerate(groups.items()):
                    kw = "elseif" if index else "if"
                    tests = " or ".join(f"{tmp} == {val}" for val in values)
                    lines.append(f"{kw} {tests} then")
                    lines += _indent(body[:-1] if result else body)
                if groups:
                    if default:
                        lines.append("else")
                        lines += _indent(default)
                    lines.append("end")
                else:
                    lines += default
                if result:
                    lines.append(result)
                    return lines, False
                if joinp is None:
                    return lines, falls_through
                off = joinp
                continue
            # unknown terminator -> stop defensively
            return lines, False

    def emit_loop(h, stop, outer):
        loop = loops[h]
        exits = set()
        for n in loop:
            for s in succ[n]:
                if s not in loop:
                    exits.add(s)
        real_exits = [e for e in exits if not _is_return_block(blocks[e])]
        loop_exit = real_exits[0] if real_exits else None
        ctx = (h, loop_exit)
        body, _ = emit_region(h, None, ctx, is_body_root=True)
        out = ["while true do"]
        out += _indent(body)
        out.append("end")
        if loop_exit is not None:
            cont, fell = emit_region(loop_exit, stop, outer)
            out += cont
            return out, fell
        return out, False

    body, _ = emit_region(cfg.entry, None, None)
    return body




# --------------------------------------------------------------------------
# Whole-module emission
# --------------------------------------------------------------------------
def _collect_call_arities(funcs):
    exports = {fn.export_index: fn.start for fn in funcs if fn.is_export}
    arities = {}
    for fn in funcs:
        for ins in fn.instrs:
            for node in expressions(ins.node):
                if not isinstance(node, Op) or node.name != "Call" or not node.args:
                    continue
                target = node.args[0]
                if isinstance(target, FnRef):
                    address = target.addr
                elif isinstance(target, Op) and target.name == "Export":
                    address = exports.get(target.args[0].value)
                else:
                    continue
                if address is not None:
                    arities.setdefault(address, set()).add(len(node.args) - 1)
    return arities


def _max_local_index(func: Function) -> int:
    return max((
        node.args[0].value
        for ins in func.instrs
        for node in expressions(ins.node)
        if isinstance(node, Op) and node.name in ("GetLocalVar", "SetLocalVar")
        and node.args and isinstance(node.args[0], Num)
    ), default=-1)


def transpile_asm(text: str, kind=None) -> str:
    funcs = parse_asm(text, kind)
    if not funcs:
        raise ValueError("No entry points in script")
    graphs = [build_cfg(fn) for fn in funcs]
    arities = _collect_call_arities(funcs)
    portals = recover_portals(graphs)
    if portals:
        portals.teleport.name = "tryTeleport"
        portals.teleport.params = ["actorSlot", "x", "y"]
        graphs = [cfg for cfg in graphs if cfg.func.start not in portals.rotations]
    recover_names(graphs)
    graphs, local_names = order_helpers(graphs)
    em = Emitter(funcs)
    em.find_packets(graphs)
    out = []
    ignored = [
        cfg.func.name for cfg in graphs
        if cfg.func.is_export and not cfg.func.var_count and _returns(cfg.blocks[cfg.entry], 0)
    ]
    if len(ignored) < 2 or "ignore" in em.reserved:
        ignored = []
    if kind == "level_script" and em.exports and set(em.exports) == set(range(len(em.exports))):
        for index, (signature, _) in unpack._LEVEL_SCRIPT_EXPORTS.items():
            if index not in em.exports:
                ignored.append(_SIG_RE.fullmatch(signature)["name"])
    for chunk in _chunk_names(local_names):
        out.append("local " + ", ".join(chunk))
    if local_names:
        out.append("")

    for cfg in graphs:
        fn = cfg.func
        if portals and fn.name == "EnterZone":
            out += portals.emit()
            continue
        if fn.name in ignored:
            continue
        last_slot = _max_local_index(fn)
        referenced = last_slot - fn.var_count + 1
        call_sizes = arities.get(fn.start, ())
        nparams = max(referenced, max(call_sizes, default=0), len(fn.params))
        pnames = [fn.slot_names.get(fn.var_count + i, f"arg{i}") for i in range(nparams)]
        operations = {
            node.name for ins in fn.instrs for node in expressions(ins.node) if isinstance(node, Op)
        }
        varargs = (
            bool(operations & {"ArgCount", "GetArg"})
            or any(size < referenced for size in call_sizes)
            or (nparams > 0 and fn.var_count + nparams >= LUAU_LOCAL_LIMIT)
        )
        params = "..." if varargs else ", ".join(pnames)
        decls = []
        if "ArgCount" in operations:
            decls.append('local argCount = select("#", ...)')
        if varargs and ("GetArg" in operations or last_slot >= fn.var_count):
            decls.append("local args = {...}")
        fnem = FnEmit(cfg, pnames, varargs)
        if fnem.indexed_locals:
            decls.append(f"local locals = table.create({fn.var_count}, 0)")
        else:
            slots = [fnem.local_ref(i) for i in range(fn.var_count) if i not in fnem.inline]
            if slots:
                decls.append("local " + ", ".join(slots) + " = " + ", ".join("0" for _ in slots))
        body = decls + structure_function(cfg, em, fnem)
        scope = "local " if not fn.is_export and not local_names else ""
        out.append(f"{scope}function {fn.name}({params})")
        out += _indent(body)
        out += ["end", ""]

    if ignored:
        fallback = _available_name("ignore", em.reserved)
        out += [f"local function {fallback}()", "    return 0", "end", ""]
        out += [f"{name} = {fallback}" for name in ignored] + [""]

    header = ['local engine = require("@engine")']
    if "description" in em.helpers:
        header.append("local TITLE, VERSION, GUID = 0, 1, 2")
    if "czech" in em.helpers:
        header.append("local CZECH = 1")
    if "layers" in em.helpers:
        header.append("local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2")
    if em.stream is not None:
        header.append(f"local NETWORK_STREAM = {em.stream}")
    header.append("")
    if em.packets:
        header += [
            "local function sendByteMessage(message, value)",
            "    engine.strm_set_size(engine.get_global(NETWORK_STREAM), 0)",
            "    engine.strm_write(engine.get_global(NETWORK_STREAM), message, 1)",
            "    engine.strm_write(engine.get_global(NETWORK_STREAM), value, 1)",
            "    engine.strm_send(engine.get_global(NETWORK_STREAM))",
            "end", "",
        ]
    for steps, helper in PLACEMENTS.items():
        if helper in em.helpers:
            header += _placement_helper(steps, helper)
    if "beforeUpdate" in em.helpers:
        header += [
            f"local function {em.before_update}(value)",
            "    return value",
            "end", "",
        ]
    if "releaseDetached" in em.helpers:
        header += [
            f"local function {em.release_detached}(view, release)",
            "    if view ~= 0 and release ~= 0 then",
            "        return engine.free_object(view)",
            "    end",
            "    return view",
            "end", "",
        ]
    if "readArgument" in em.helpers:
        header += [
            "local function readArgument(args, index)",
            '    assert(index >= 0 and index < #args, "argument outside script frame")',
            "    return args[index + 1]",
            "end", "",
        ]
    if "writeArgument" in em.helpers:
        header += [
            "local function writeArgument(args, index, value)",
            '    assert(index >= 0 and index < #args, "argument outside script frame")',
            "    args[index + 1] = value",
            "    return value",
            "end", "",
        ]
    if "signed" in em.helpers:
        header += [
            "local function signed(value)",
            "    return (value + 2147483648) % 4294967296 - 2147483648",
            "end", "",
        ]
    if "multiply" in em.helpers:
        header += [
            "local function multiply(lhs, rhs)",
            "    local low = lhs % 65536",
            "    return signed(low * rhs + (lhs - low) * (rhs % 65536))",
            "end", "",
        ]
    if "divide" in em.helpers:
        header += [
            "local function divide(dividend, divisor)",
            '    assert(divisor ~= 0, "integer division by zero")',
            '    assert(dividend ~= -2147483648 or divisor ~= -1, "integer division overflow")',
            "    local quotient = math.modf(dividend / divisor)",
            "    return quotient",
            "end", "",
        ]
    if "clamp" in em.helpers:
        header += [
            "local function clamp(upper, lower, value)",
            "    return math.max(lower, math.min(upper, value))",
            "end", "",
        ]
    if "releaseString" in em.helpers:
        header += ["local function releaseString(value)", "    return 0", "end", ""]
    if "wideString" in em.helpers:
        header += [
            "local function wideString(text, index)",
            "    if text == 0 then return 0 end",
            "    local length = 0",
            "    for _, code in utf8.codes(text) do",
            "        if code > 65535 then",
            "            code -= 65536",
            "            if length == index then return 55296 + math.floor(code / 1024) end",
            "            length += 1",
            "            code = 56320 + code % 1024",
            "        end",
            "        if length == index then return code end",
            "        length += 1",
            "    end",
            "    return index == nil and length or 0",
            "end", "",
        ]
    return "\n".join(header + out)


def _chunk_names(names, width=92):
    chunk = []
    for name in names:
        if chunk and len(", ".join(chunk + [name])) + len("local ") > width:
            yield chunk
            chunk = []
        chunk.append(name)
    if chunk:
        yield chunk


def disassemble_resource(raw: bytes, kind="level_script") -> str:
    if len(raw) < 12:
        raise ValueError("Truncated CDSScript header")
    size, count, globals_count = struct.unpack_from("<iii", raw)
    end = 12 + size
    if size <= 0 or count <= 0 or globals_count < 0 or end + 4 * count > len(raw):
        raise ValueError("Invalid CDSScript header")
    exports = struct.unpack_from(f"<{count}i", raw, end)
    if any(entry < 0 or entry >= size for entry in exports):
        raise ValueError("Export offset outside CDSScript bytecode")
    text = unpack._disassemble_script(raw[12:end], exports, kind=kind)
    return text.encode("utf-16-le", "surrogatepass").decode("utf-16-le")


def transpile_resource(raw: bytes, kind="level_script") -> str:
    return transpile_asm(disassemble_resource(raw, kind), kind)


def level_scripts(path: Path):
    with path.open("rb") as source, mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data:
        overlay = unpack.find_pe_overlay_start(data) if path.suffix.lower() == ".exe" else 0
        info, offsets = unpack.container_directory(data, overlay)
        blocks = {}

        def read(start, length):
            end = start + length
            if start < 0 or length < 0 or end > info.uncompressed_size:
                raise ValueError(f"Invalid EAP range {start}..{end}")
            first = start // unpack.CHUNK_SIZE
            last = (end - 1) // unpack.CHUNK_SIZE
            for index in range(first, last + 1):
                if index not in blocks:
                    blocks[index] = unpack.decompress_chunk(data, info, offsets, index)
            chunk = b"".join(blocks[i] for i in range(first, last + 1))
            offset = start % unpack.CHUNK_SIZE
            return chunk[offset:offset + length]

        count, = struct.unpack("<i", read(0, 4))
        headers, origin, _ = unpack.parse_eap_bundle(read(0, 8 + count * unpack.HEADER_RECORD_STRIDE))
        for header in headers:
            if header.class_id == unpack.CLASS_SCRIPT:
                start = origin + header.position
                if header.position < 0 or struct.unpack("<I", read(start, 4))[0] != header.class_id:
                    raise ValueError(f"Invalid script record {header.id}")
                yield header.id, read(start + 4, header.size)


def compile_maps(directory: Path, destination: Optional[Path]) -> int:
    files = sorted(p for p in directory.iterdir() if p.is_file() and p.suffix.lower() == ".eap")
    if not files:
        raise ValueError(f"No EAP maps in {directory}")
    failures = scripts = 0
    for path in files:
        try:
            entries = list(level_scripts(path))
            if not entries:
                raise ValueError("No level scripts")
            for resource, raw in entries:
                output = transpile_resource(raw)
                if destination:
                    _write(destination / path.stem / f"{resource}.luau", output)
                print(f"{path.name} {resource} {output.count('function ')} functions")
                scripts += 1
        except (ValueError, OSError, struct.error, RecursionError, IndexError) as error:
            print(f"{path.name} failed: {error}")
            failures += 1
    print(f"{len(files)} EAP files, {scripts} scripts, {failures} failures")
    return int(failures > 0)


def _source_name(path):
    return path.name.removesuffix(".script.asm").removesuffix(".bin")


def compile_script(path: Path, resource: Optional[int] = None) -> str:
    if path.suffix.lower() in (".eap", ".exe"):
        scripts = [raw for key, raw in level_scripts(path) if resource is None or key == resource]
        if len(scripts) != 1:
            selector = f" with ID {resource}" if resource is not None else ""
            raise ValueError(f"Expected one level script{selector} in {path}, got {len(scripts)}")
        return transpile_resource(scripts[0])
    if resource is not None:
        raise ValueError("--resource requires a game executable or EAP file")
    name = _source_name(path)
    kind = SCRIPT_KINDS.get(name.split("_")[-1], "level_script")
    if path.suffix == ".bin":
        return transpile_resource(path.read_bytes(), kind)
    text = path.read_text(encoding="utf-8-sig")
    sibling = path.with_name(name + ".bin")
    if path.name.endswith(".script.asm") and " ; GetInfo(" in text and sibling.exists():
        return transpile_resource(sibling.read_bytes(), kind)
    return transpile_asm(text, kind)


def _scripts(root: Path):
    scripts = {}
    for suffix in ("script.asm", "bin"):
        for path in sorted(root.glob(f"**/*Script.{suffix}")):
            name = _source_name(path)
            if name.split("_")[-1] in SCRIPT_KINDS:
                scripts[path.parent, name] = path
    yield from sorted(scripts.values(), key=lambda p: (p.parent != root / "overlay", str(p).casefold()))


DEFAULT_OUT = REPO / "open_bulanci" / "assets" / "levels"
STOCK_DIR = REPO / "open_bulanci" / "paks" / "base_levels" / "levels"


def _write(path: Path, code: str):
    if path.resolve().is_relative_to(STOCK_DIR.resolve()):
        raise ValueError(f"Refusing to overwrite an authored level: {path}")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(code, encoding="utf-8", newline="\n")


def batch(out_dir: Path, *, root: Path = REPO / "unpacked", check=False) -> int:
    generated = set()
    count = 0
    for script in _scripts(root):
        if not check and script.parent == root / "overlay" and _source_name(script).endswith("_Script"):
            continue
        try:
            code = compile_script(script)
        except ValueError as exc:
            raise ValueError(f"{script}: {exc}") from exc
        count += 1
        if not check:
            name = _source_name(script) + ".lua"
            destination = script.parent.relative_to(root) / name if name in generated else Path(name)
            _write(out_dir / destination, code)
            generated.add(name)
    print(f"{'Checked' if check else 'Generated'} {count} Luau scripts")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--resource", type=int, help="Level script ID in a game executable or EAP file")
    parser.add_argument("--maps", action="store_true", help="Check all EAP scripts, optionally emit per-map Luau")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--all", "--batch", action="store_true")
    parser.add_argument("source", type=Path, nargs="?")
    parser.add_argument("destination", type=Path, nargs="?")
    args = parser.parse_args()
    if args.resource is not None and (args.source is None or args.maps or args.all or args.self_test):
        parser.error("--resource requires a single input file")
    if args.maps:
        if args.source is None:
            parser.error("--maps requires an EAP directory")
        return compile_maps(args.source, args.destination)
    if args.all or args.self_test or args.source is None:
        return batch(args.source or DEFAULT_OUT, check=args.self_test)
    code = compile_script(args.source, args.resource)
    if args.destination is None:
        sys.stdout.write(code)
    else:
        _write(args.destination, code)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError, struct.error, RecursionError, IndexError) as exc:
        sys.exit(f"Script conversion failed: {exc}")
