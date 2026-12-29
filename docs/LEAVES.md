# Leaf-first matching

Work on the VC8 binary first. Defer the Rust port. Use the preferred VA as
the identity. Names, types, ownership, EH parents, old match reports and
OpenBulanci are hypotheses. Check the original instructions, callers and
object layout before adopting any of them.

## One worker

Use one worker number per isolated worktree. The reader finds the main
checkout's frozen queue. Each assigned entry has a decimal size in bytes.

```sh
python scripts/leaf_work.py --worker 7
python scripts/leaf_work.py --va 0x446ca0
python scripts/zword_view.py 446ca0
tools/kuna/kuna decompile orig/bulanci.exe 0x446ca0 --json
```

Run optional tools from the main checkout if missing in a worktree.
Check the full block ranges and incoming references, including vtable
references in Ghidra. The packet's incoming list covers known code edges.
Zero direct callers is common for callbacks. Keep annotations local until
review. Zword's citations outside the body and Kuna's extra starts merit
inspection. Neither tool establishes function boundaries.

Use a private source under `build/<VA>/` for fast experiments. Multiple
workers can own different functions in the same translation unit, especially
`_Globals.cpp`. Integrate by address between the existing !FUNC markers in
separate worktrees. Coordinate shared declarations with the integrator.
Rerun the comparison on the final unit and recheck all affected functions
after merging header or layout changes.

```sh
# Existing seven-byte smoke check on Windows or Linux with Wine
python scripts/match_leaf.py 0x401050 7 src/bulanci/CMenu.cpp --symbol '?CMenu_GetAppSubstruct@CMenu@@QAEHXZ'
# Runtime example on the prepared Linux host
sh scripts/frida/trace_leaf.sh 0x4010f0 --stack 3 --hits 2
```

Following [fnv_decomp](https://github.com/momusdigital/fnv_decomp), bind
the decorated symbol to its reviewed VA and resolve references before
comparing bytes. Single-function snippets can omit `--symbol`. Supply
repeated `--bind SYMBOL=0xVA` for known DIR32 and REL32 targets. Never
infer bindings by forcing a match. Record the command and evidence with the
change. A match covers one contiguous code COMDAT only. Data, EH tables,
other functions, final linking and runtime behavior need separate checks.
Frida captures raw register and stack observations from the original. The
Linux launcher serializes captures in a shared Wine prefix. Windows users
can run `python scripts/frida/trace_leaf.py` with Frida installed.

## Coordinator

Keep the queue fixed during a batch. To change the worker count or refresh
after integration, run in the main checkout with the current block export.

```sh
uv run scripts/leaf_queue.py --workers 32
uv run --with pefile==2024.8.26 scripts/kuna_audit.py > build/kuna.tsv
python scripts/zword_view.py --jsonl $(awk -F, '$2=="leaf" {print $1}' build/queue/functions.csv) > build/queue/zword.jsonl
uv run scripts/leaf_queue_test.py
python scripts/match_leaf_test.py
```

The local `build/queue/functions.csv` lists all internal entries. Only
`leaf` rows receive worker numbers, balanced by code size. `recheck` rows
already contain a body. `dependent` rows have known dependencies. `review`
includes unresolved transfers, disputed ranges, thunks, possible helpers
and missing source markers. Rank starts at zero and increases over known
callee components. Recursive groups share a component. Review blockers
before promoting callers, even at rank zero. `missing.txt` lists old mapping
entries absent from the database. `gaps.txt` lists uncovered .text spans
with boundary INT3 bytes stripped. They may contain data or padding.

The current host uses Ghidra 12.2 and project-local MCP 7.3.0 on loopback
port 8098. Start with `systemctl --user start bulanci-mcp` after reboot.
Restart Codex here to pick up the local configuration. Stop the service
before opening the same database in the GUI or exporting again.

```sh
export JAVA_HOME=/GitHub/re-tools/jdk-25.0.5+8
systemctl --user stop bulanci-mcp
/GitHub/re-tools/ghidra_12.2_PUBLIC/support/analyzeHeadless "$PWD" bulanci \
  -process bulanci.exe -readOnly -noanalysis -scriptPath "$PWD/scripts/ghidra" \
  -postScript ExportBlocks.java "$PWD/build/blocks.jsonl"
systemctl --user start bulanci-mcp
```

The DB, tool installations, service configuration and generated artifacts
are local. The exporter uses inclusive VAs, preserves computed edges and
uses the instruction prototype to distinguish tail jumps from call overrides.
Capstone independently scans the pinned PE for omitted transfers and
truncation. This audits the existing database and cannot discover every
missing function.
