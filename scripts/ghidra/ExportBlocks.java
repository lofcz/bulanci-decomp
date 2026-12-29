// Export Ghidra's internal function bodies and x86 basic blocks as JSONL.
// analyzeHeadless DIR PROJECT -process bulanci.exe -readOnly -noanalysis \
//   -scriptPath "$PWD/scripts/ghidra" -postScript ExportBlocks.java "$PWD/build/blocks.jsonl"
// All addresses are integer VAs, both ends of each range are inclusive.
//@category bulanci

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.block.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.io.BufferedWriter;
import java.nio.file.*;
import java.util.*;

public class ExportBlocks extends GhidraScript {
    private record Edge(long site, String kind, Long target, boolean computed, String external) {}
    private record Block(long start, long end, List<Edge> edges) {}
    private record Row(long entry, String name, String source, String convention, boolean thunk,
                       Long thunk_target, boolean split_instruction, List<long[]> ranges, List<Block> blocks) {}

    // CALL_RETURN overrides make many MSVC tail jumps look like calls.
    private FlowType machineFlow(Instruction ins) {
        return ins.getPrototype().getFlowType(ins.getInstructionContext());
    }

    private Edge edge(Instruction ins, String kind, Address dest) {
        String external = null;
        if (dest != null && dest.isExternalAddress()) {
            Symbol symbol = currentProgram.getSymbolTable().getPrimarySymbol(dest);
            external = symbol == null ? dest.toString() : symbol.getName(true);
        }
        Long target = dest != null && dest.isMemoryAddress() ? dest.getOffset() : null;
        boolean computed = !kind.equals("fallthrough") && machineFlow(ins).isComputed();
        return new Edge(ins.getAddress().getOffset(), kind, target, computed, external);
    }

    private Block block(AddressRange range) throws Exception {
        List<Edge> edges = new ArrayList<>();
        InstructionIterator it = currentProgram.getListing().getInstructions(
            new AddressSet(range.getMinAddress(), range.getMaxAddress()), true);
        while (it.hasNext()) {
            monitor.checkCancelled();
            Instruction ins = it.next();
            FlowType flow = machineFlow(ins);
            // BasicBlockModel allows nonterminal calls anywhere within a block.
            if (flow.isCall() || flow.isJump()) {
                String kind = flow.isCall() ? "call" : "jump";
                Address[] targets = ins.getFlows();
                if (targets == null || targets.length == 0) {
                    edges.add(edge(ins, kind, null));
                } else {
                    Arrays.sort(targets);
                    for (Address dest : targets) {
                        edges.add(edge(ins, kind, dest));
                    }
                }
            } else if (flow.isTerminal()) {
                edges.add(edge(ins, "return", null));
            }
            if (!it.hasNext() && ins.getFallThrough() != null) {
                edges.add(edge(ins, "fallthrough", ins.getFallThrough()));
            }
        }
        return new Block(range.getMinAddress().getOffset(), range.getMaxAddress().getOffset(), edges);
    }

    private Row row(Function fn, BasicBlockModel model) throws Exception {
        AddressSetView body = fn.getBody();
        List<long[]> ranges = new ArrayList<>();
        boolean split = false;
        Listing listing = currentProgram.getListing();
        for (AddressRange r : body) {
            ranges.add(new long[]{r.getMinAddress().getOffset(), r.getMaxAddress().getOffset()});
            Instruction first = listing.getInstructionContaining(r.getMinAddress());
            Instruction last = listing.getInstructionContaining(r.getMaxAddress());
            split |= first != null && !first.getMinAddress().equals(r.getMinAddress());
            split |= last != null && !last.getMaxAddress().equals(r.getMaxAddress());
        }
        List<Block> blocks = new ArrayList<>();
        CodeBlockIterator it = model.getCodeBlocksContaining(body, monitor);
        while (it.hasNext()) {
            // Clip blocks at disputed boundaries, preserving edges across them.
            for (AddressRange r : it.next().intersect(body)) {
                blocks.add(block(r));
            }
        }
        blocks.sort(Comparator.comparingLong(Block::start));
        Function thunked = fn.getThunkedFunction(false);
        Long target = thunked == null || thunked.isExternal() ? null : thunked.getEntryPoint().getOffset();
        return new Row(fn.getEntryPoint().getOffset(), fn.getName(true),
            fn.getSymbol().getSource().name(), fn.getCallingConventionName(), fn.isThunk(),
            target, split, ranges, blocks);
    }

    @Override
    public void run() throws Exception {
        if (getScriptArgs().length != 1) {
            throw new IllegalArgumentException("Expected output JSONL path");
        }
        Path out = Path.of(getScriptArgs()[0]).toAbsolutePath();
        Files.createDirectories(out.getParent());
        Path tmp = Files.createTempFile(out.getParent(), "blocks-", ".tmp");
        Gson gson = new GsonBuilder().serializeNulls().disableHtmlEscaping().create();
        BasicBlockModel model = new BasicBlockModel(currentProgram);
        int functions = 0, blocks = 0;
        try {
            try (BufferedWriter writer = Files.newBufferedWriter(tmp)) {
                for (Function fn : currentProgram.getFunctionManager().getFunctions(true)) {
                    monitor.checkCancelled();
                    Row row = row(fn, model);
                    writer.write(gson.toJson(row));
                    writer.newLine();
                    functions++;
                    blocks += row.blocks().size();
                }
                monitor.checkCancelled();
            }
            Files.move(tmp, out, StandardCopyOption.REPLACE_EXISTING);
        } finally {
            Files.deleteIfExists(tmp);
        }
        printf("Exported %d functions and %d blocks to %s\n", functions, blocks, out);
    }
}
