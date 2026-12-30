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

    fn animation(&mut self, depth: u8) -> Result<String> {
        let position = self.arguments(2, depth)?;
        let flags = self.byte()?;
        let mut tracks = Vec::new();
        for _ in 0..self.byte()? {
            tracks.push(self.int()?.to_string());
        }
        Ok(format!(
            "e.create_anim({position},{flags},{{{}}})",
            tracks.join(",")
        ))
    }

    fn select_value(&mut self, depth: u8) -> Result<String> {
        let key = self.expr(depth + 1)?;
        let mut values = BTreeMap::new();
        for _ in 0..self.byte()? {
            values.insert(self.int()?, self.int()?);
        }
        let mut table = String::new();
        for (index, value) in values {
            write!(table, "[{index}]={value},")?;
        }
        Ok(format!("(({{{table}}})[{key}] or -1)"))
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
            4 | 5 => {
                let operator = if op == 4 { "+" } else { "-" };
                let lhs = self.expr(depth + 1)?;
                let rhs = self.expr(depth + 1)?;
                return Ok(format!("signed({lhs} {operator} {rhs})"));
            }
            6..=10 => {
                let name =
                    ["multiply", "divide", "clamp", "math.min", "math.max"][(op - 6) as usize];
                let count = if op == 8 { 3 } else { 2 };
                return Ok(format!("{name}({})", self.arguments(count, depth)?));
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
            15 => return Ok("argc".to_owned()),
            16 => return Ok(format!("argument(v,base,argc,{})", self.expr(depth + 1)?)),
            25 => return self.select_value(depth),
            26 => return self.expr(depth + 1),
            27 => return self.literal(),
            28 => return Ok(format!("discard({})", self.expr(depth + 1)?)),
            29 | 30 => return Ok(format!("wide({})", self.arguments(op - 28, depth)?)),
            31 | 32 => {
                let shift = if op == 31 { "rshift" } else { "lshift" };
                let value = self.expr(depth + 1)?;
                let bits = self.expr(depth + 1)?;
                return Ok(format!("signed(bit32.{shift}({value},{bits} % 32))"));
            }
            33..=35 => {
                let name = ["band", "bor", "bnot"][(op - 33) as usize];
                let count = if op == 35 { 1 } else { 2 };
                return Ok(format!(
                    "signed(bit32.{name}({}))",
                    self.arguments(count, depth)?
                ));
            }
            36 => return Ok(format!("signed(-({}))", self.expr(depth + 1)?)),
            37 => ("strm_create_mem", 2),
            38 => ("strm_destroy", 1),
            39 => ("strm_write", 3),
            40 => ("strm_read", 2),
            41 => ("strm_seek", 2),
            42 => ("strm_set_size", 2),
            43 => ("strm_get_pos", 1),
            44 => ("strm_get_size", 1),
            45 => return self.animation(depth),
            46 => {
                return Ok(format!(
                    "e.create_image({},{})",
                    self.arguments(2, depth)?,
                    self.int()?
                ))
            }
            47 => ("create_obstacle", 4),
            48 => ("set_obstacle_bounds", 5),
            49 => ("set_order_axis", 2),
            50 => ("insert_bulanci", 0),
            51 => ("insert_view", 1),
            52 => ("set_insert_mode", 1),
            53 => return Ok(format!("e.load_preface({})", self.int()?)),
            54 => return Ok(format!("e.set_music({},{})", self.int()?, self.int()?)),
            55 => ("set_active", 2),
            56 => ("bind_to_slot", 2),
            57 => ("resort_depth", 1),
            58 => ("set_position", 3),
            59 => ("show_view", 1),
            60 => ("hide_view", 1),
            61 => ("evaluate_and_return_first", 3),
            62 => ("get_slot", 1),
            63 => ("set_anim", 3),
            64 => ("pause_anim", 1),
            65 => ("play_slot_sound", 2),
            66 => ("set_anim_stop_frame", 2),
            67 => ("fire_shot", 5),
            68 => ("register_timer", 3),
            69 => ("resume_timer", 1),
            70 => ("suspend_timer", 1),
            71 => ("release_timer", 1),
            72 => ("set_timer_delay", 2),
            73 => ("define_simple_trace_area", 5),
            74 => ("is_server", 0),
            75 => ("strm_send", 1),
            76 => ("set_comm_strm", 1),
            77 => ("is_net", 0),
            78 => ("set_opacity", 2),
            79 => {
                return Ok(format!(
                    "e.set_image_mask({},{})",
                    self.expr(depth + 1)?,
                    self.int()?
                ))
            }
            80 => ("play_anim", 2),
            81 => ("set_timer_data", 2),
            82 => ("get_timer_data", 1),
            83 => ("define_trace_area", 6),
            84 => ("teleport_player", 1),
            85 => ("teleport_player_to", 4),
            86 => ("remove_view", 2),
            87 => ("is_animation_playing", 1),
            88 => ("seek_anim", 2),
            89 => ("new_collection", 0),
            90 => ("collection_count", 1),
            91 => ("collection_resize", 3),
            92 => ("collection_get", 2),
            93 => ("collection_set", 3),
            94 => ("collection_remove", 4),
            95 => ("collection_insert", 3),
            96 => ("free_object", 1),
            97 => return Ok(format!("e.get_resource({})", self.int()?)),
            98 => ("fire_shot_ex", 6),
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
            18..=23 => {
                let comparison = ["==", "<", ">", "<=", ">=", "~="][(op - 18) as usize];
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

pub fn translate(bytes: &[u8]) -> Result<String> {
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
local function signed(value)
    return (value + 2147483648) % 4294967296 - 2147483648
end
local function multiply(lhs, rhs)
    local low = lhs % 65536
    return signed(low * rhs + (lhs - low) * (rhs % 65536))
end
local function divide(dividend, divisor)
    assert(divisor ~= 0, "integer division by zero")
    return signed(math.modf(dividend / divisor))
end
local function clamp(upper, lower, value)
    return math.max(lower, math.min(upper, value))
end
local function wide(text, index)
    if text == 0 then return 0 end
    local length = 0
    for _, code in utf8.codes(text) do
        if code > 65535 then
            code -= 65536
            if length == index then return 55296 + math.floor(code / 1024) end
            length += 1
            code = 56320 + code % 1024
        end
        if length == index then return code end
        length += 1
    end
    return if index == nil then length else 0
end
local function argument(v,base,argc,index)
    assert(index >= 0 and index < argc, "argument outside script frame")
    return v[base + index]
end
local function put(v,i,x) v[i]=x return x end
local function discard(...) return 0 end
local function call(entry,...)
    local v = {}
    local base = locals[entry]
    local argc = select("#",...)
    for i=0,base-1 do v[i]=0 end
    for i=1,argc do v[base+i-1]=select(i,...) end
    local pc,result=entry+1,0
    while pc do pc,result=blocks[pc](v,base,argc) end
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
            writeln!(output, "blocks[{pc}]=function(v,base,argc)")?;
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
