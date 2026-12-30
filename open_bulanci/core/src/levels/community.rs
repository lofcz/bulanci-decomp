use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

pub const MAX_BYTES: usize = 1024 * 1024;
const EXPORTS: [&str; 11] = [
    "Describe",
    "Initialize",
    "Shutdown",
    "ImageNotify",
    "Hit",
    "HitSuccess",
    "Timer",
    "EnterZone",
    "LeaveZone",
    "Receive",
    "Start",
];

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
    globals: usize,
    functions: BTreeSet<usize>,
    blocks: BTreeSet<usize>,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8> {
        let value = self
            .bytes
            .get(self.pos)
            .context("incomplete script operand")?;
        self.pos += 1;
        Ok(*value)
    }

    fn int(&mut self) -> Result<i32> {
        let bytes = self
            .bytes
            .get(self.pos..self.pos + 4)
            .context("incomplete script integer")?;
        self.pos += 4;
        Ok(i32::from_le_bytes(bytes.try_into().unwrap()))
    }

    fn address(&mut self) -> Result<usize> {
        let value = self.int()? as usize;
        ensure!(value < self.bytes.len(), "script target outside program");
        Ok(value)
    }

    fn literal(&mut self) -> Result<String> {
        let mut units = Vec::new();
        loop {
            let code = u16::from_le_bytes([self.byte()?, self.byte()?]);
            if code == 0 {
                break;
            }
            units.push(code);
        }
        let mut literal = String::from("\"");
        for byte in String::from_utf16(&units)?.bytes() {
            write!(literal, "\\{byte:03}")?;
        }
        literal.push('"');
        Ok(literal)
    }

    fn arguments(&mut self, count: u8, depth: u8) -> Result<String> {
        let mut args = Vec::with_capacity(count as usize);
        for _ in 0..count {
            args.push(self.expr(depth + 1)?);
        }
        Ok(args.join(","))
    }

    fn expr(&mut self, depth: u8) -> Result<String> {
        ensure!(depth < 64, "level expression nesting exceeds limit");
        let op = self.byte()?;
        let (name, count) = match op {
            0 => return Ok(self.int()?.to_string()),
            1 => ("rand", 2),
            2 | 11 => {
                let slot = self.byte()?;
                ensure!((slot as usize) < self.globals, "global slot outside script");
                return if op == 2 {
                    Ok(format!("e.get_global({slot})"))
                } else {
                    Ok(format!("e.set_global({slot},{})", self.expr(depth + 1)?))
                };
            }
            3 => return Ok(format!("v[{}]", self.byte()?)),
            4 => {
                return Ok(format!(
                    "({}+{})",
                    self.expr(depth + 1)?,
                    self.expr(depth + 1)?
                ))
            }
            12 => return Ok(format!("put(v,{},{})", self.byte()?, self.expr(depth + 1)?)),
            14 => {
                let target = self.address()?;
                self.functions.insert(target);
                let count = self.byte()?;
                let args = self.arguments(count, depth)?;
                return Ok(if count == 0 {
                    format!("call({target})")
                } else {
                    format!("call({target},{args})")
                });
            }
            27 => return self.literal(),
            37 => ("strm_create_mem", 2),
            38 => ("strm_destroy", 1),
            39 => ("strm_write", 3),
            40 => ("strm_read", 2),
            42 => ("strm_set_size", 2),
            46 => {
                return Ok(format!(
                    "e.create_image({},{})",
                    self.arguments(2, depth)?,
                    self.int()?
                ))
            }
            47 => ("create_obstacle", 4),
            49 => ("set_order_axis", 2),
            50 => ("insert_bulanci", 0),
            51 => ("insert_view", 1),
            52 => ("set_insert_mode", 1),
            53 => return Ok(format!("e.load_preface({})", self.int()?)),
            54 => return Ok(format!("e.set_music({},{})", self.int()?, self.int()?)),
            74 => ("is_server", 0),
            75 => ("strm_send", 1),
            76 => ("set_comm_strm", 1),
            77 => ("is_net", 0),
            83 => ("define_trace_area", 6),
            85 => ("teleport_player_to", 4),
            99 => ("enable_fire_through", 2),
            100 => ("insert_vampires", 0),
            101 => ("insert_opponent", 4),
            102 => ("create_mine", 2),
            _ => bail!("unsupported editor opcode {op} at {}", self.pos - 1),
        };
        Ok(format!("e.{name}({})", self.arguments(count, depth)?))
    }

    fn branch(&mut self) -> Result<usize> {
        let target = self.address()?;
        self.blocks.insert(target);
        Ok(target)
    }

    fn statement(&mut self) -> Result<(String, bool)> {
        let op = self.byte()?;
        match op {
            13 => Ok((format!("return {}", self.branch()?), true)),
            17 => Ok((format!("return nil,{}", self.expr(0)?), true)),
            18 | 23 => {
                let comparison = if op == 18 { "==" } else { "~=" };
                let lhs = self.expr(0)?;
                let rhs = self.expr(0)?;
                Ok((
                    format!(
                        "if {lhs}{comparison}{rhs} then return {} end",
                        self.branch()?
                    ),
                    false,
                ))
            }
            24 => {
                let mut code = format!("do local key = {}\n", self.expr(0)?);
                for _ in 0..self.byte()? {
                    writeln!(
                        code,
                        "if key=={} then return {} end",
                        self.int()?,
                        self.branch()?
                    )?;
                }
                code.push_str("end");
                Ok((code, false))
            }
            _ => {
                self.pos -= 1;
                Ok((format!("discard({})", self.expr(0)?), false))
            }
        }
    }
}

pub(super) fn translate(bytes: &[u8]) -> Result<String> {
    ensure!(bytes.len() <= MAX_BYTES, "level script is too large");
    let mut reader = Reader {
        bytes,
        pos: 0,
        globals: 0,
        functions: BTreeSet::new(),
        blocks: BTreeSet::new(),
    };
    let length = reader.int()? as usize;
    let exports = reader.int()? as usize;
    reader.globals = reader.int()? as usize;
    ensure!(
        exports == EXPORTS.len() && (3..=256).contains(&reader.globals),
        "invalid level script header"
    );
    ensure!(
        length <= MAX_BYTES && bytes.len() == 12 + length + 4 * exports,
        "invalid level script size"
    );
    reader.pos = 12 + length;
    let mut entries = Vec::new();
    for _ in EXPORTS {
        let entry = reader.int()? as usize;
        ensure!(entry < length, "export address outside script");
        reader.functions.insert(entry);
        entries.push(entry);
    }
    reader.bytes = &bytes[12..12 + length];
    let mut locals = BTreeMap::new();
    let mut statements = BTreeMap::new();
    let mut starts = BTreeSet::new();
    let mut used = vec![false; length];
    while !reader.functions.is_empty() || !reader.blocks.is_empty() {
        if let Some(entry) = reader.functions.pop_first() {
            if locals.contains_key(&entry) {
                continue;
            }
            ensure!(!used[entry], "overlapping script function");
            used[entry] = true;
            locals.insert(entry, reader.bytes[entry]);
            reader.pos = entry + 1;
        } else {
            reader.pos = reader.blocks.pop_first().unwrap();
        }
        starts.insert(reader.pos);
        while !statements.contains_key(&reader.pos) {
            let start = reader.pos;
            let (line, last) = reader.statement()?;
            ensure!(
                !used[start..reader.pos].contains(&true),
                "overlapping script instructions"
            );
            used[start..reader.pos].fill(true);
            statements.insert(start, (line, last));
            if last {
                break;
            }
        }
    }
    ensure!(!used.contains(&false), "unreachable bytes in editor script");
    let mut output = String::from(
        r##"
local e = require("@engine")
local blocks = {}
local locals = {}
local function put(v,i,x) v[i]=x return x end
local function discard(...) end
local function call(entry,...)
    local v = {}
    local base = locals[entry]
    for i=1,select("#",...) do v[base+i-1]=select(i,...) end
    local pc,result=entry+1,0
    while pc do pc,result=blocks[pc](v) end
    return result
end
"##,
    );
    for (entry, count) in locals {
        writeln!(output, "locals[{entry}]={count}")?;
    }
    let mut in_block = false;
    for (pc, (line, last)) in statements {
        if starts.contains(&pc) {
            if in_block {
                writeln!(output, "return {pc}\nend")?;
            }
            writeln!(output, "blocks[{pc}]=function(v)")?;
            in_block = true;
        }
        ensure!(in_block, "incomplete script block");
        writeln!(output, "{line}")?;
        if last {
            output.push_str("end\n");
            in_block = false;
        }
    }
    for (name, entry) in EXPORTS.iter().zip(entries) {
        writeln!(output, "function {name}(...) return call({entry},...) end")?;
    }
    Ok(output)
}
