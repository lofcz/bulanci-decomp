use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

pub const MAX_BYTES: usize = 1024 * 1024;
const INT_CONST: u8 = 0;
const RETURN: u8 = 17;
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
        for ch in String::from_utf16(&units)?.chars() {
            match ch {
                '"' => literal.push_str("\\\""),
                '\\' => literal.push_str("\\\\"),
                '\r' => literal.push_str("\\r"),
                '\n' => literal.push_str("\\n"),
                '\t' => literal.push_str("\\t"),
                c if c.is_ascii_control() => write!(literal, "\\{:03}", c as u32)?,
                c => literal.push(c),
            }
        }
        literal.push('"');
        Ok(literal)
    }

    fn arguments(&mut self, count: u8, depth: u8) -> Result<String> {
        let mut args = Vec::with_capacity(count as usize);
        for _ in 0..count {
            args.push(self.expr(depth + 1)?);
        }
        Ok(args.join(", "))
    }

    fn animation(&mut self, depth: u8) -> Result<String> {
        let position = self.arguments(2, depth)?;
        let flags = self.byte()?;
        let mut tracks = Vec::new();
        for _ in 0..self.byte()? {
            tracks.push((self.int()? as u32).to_string());
        }
        Ok(format!(
            "engine.create_anim({position}, {flags}, {{{}}})",
            tracks.join(", ")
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
            write!(table, "[{index}] = {value}, ")?;
        }
        Ok(format!("(({{{table}}})[{key}] or -1)"))
    }

    fn expr(&mut self, depth: u8) -> Result<String> {
        ensure!(depth < 64, "level expression nesting exceeds limit");
        let op = self.byte()?;
        let (name, count) = match op {
            INT_CONST => return Ok(self.int()?.to_string()),
            1 => ("rand", 2),
            2 | 11 => {
                let slot = self.byte()?;
                ensure!((slot as usize) < self.globals, "global slot outside script");
                return if op == 2 {
                    Ok(format!("engine.get_global({slot})"))
                } else {
                    Ok(format!(
                        "engine.set_global({slot}, {})",
                        self.expr(depth + 1)?
                    ))
                };
            }
            3 => return Ok(format!("readSlot(slots, {})", self.byte()?)),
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
            12 => {
                return Ok(format!(
                    "writeSlot(slots, {}, {})",
                    self.byte()?,
                    self.expr(depth + 1)?
                ))
            }
            14 => {
                let target = self.address()?;
                self.functions.insert(target);
                let count = self.byte()?;
                let args = self.arguments(count, depth)?;
                return Ok(format!("call({target}, {{{args}}})"));
            }
            15 => return Ok("argumentCount".to_owned()),
            16 => {
                return Ok(format!(
                    "argument(slots, localCount, argumentCount, {})",
                    self.expr(depth + 1)?
                ))
            }
            25 => return self.select_value(depth),
            26 => return self.expr(depth + 1),
            27 => return self.literal(),
            28 => return Ok(format!("discard({})", self.expr(depth + 1)?)),
            29 | 30 => return Ok(format!("wide({})", self.arguments(op - 28, depth)?)),
            31 | 32 => {
                let shift = if op == 31 { "rshift" } else { "lshift" };
                let value = self.expr(depth + 1)?;
                let bits = self.expr(depth + 1)?;
                return Ok(format!("signed(bit32.{shift}({value}, {bits} % 32))"));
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
                    "engine.create_image({}, {})",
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
            53 => return Ok(format!("engine.load_preface({})", self.int()?)),
            54 => {
                return Ok(format!(
                    "engine.set_music({}, {})",
                    self.int()?,
                    self.int()?
                ))
            }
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
                    "engine.set_image_mask({}, {})",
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
            86 => {
                let view = self.expr(depth + 1)?;
                let constant = self.bytes.get(self.pos) == Some(&INT_CONST);
                let release = self.expr(depth + 1)?;
                return if constant {
                    Ok(format!("engine.remove_view({view}, {release})"))
                } else {
                    Ok(format!(
                        "releaseDetached(engine.remove_view({view}, 0), {release})"
                    ))
                };
            }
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
            97 => return Ok(format!("engine.get_resource({})", self.int()?)),
            98 => ("fire_shot_ex", 6),
            99 => ("enable_fire_through", 2),
            100 => ("insert_vampires", 0),
            101 => ("insert_opponent", 4),
            102 => ("create_mine", 2),
            _ => bail!("unsupported editor opcode {op} at {}", self.pos - 1),
        };
        Ok(format!("engine.{name}({})", self.arguments(count, depth)?))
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
            RETURN => Ok((format!("return nil, {}", self.expr(0)?), true)),
            18..=23 => {
                let comparison = ["==", "<", ">", "<=", ">=", "~="][(op - 18) as usize];
                let lhs = self.expr(0)?;
                let rhs = self.expr(0)?;
                Ok((
                    format!(
                        "if {lhs} {comparison} {rhs} then return {} end",
                        self.branch()?
                    ),
                    false,
                ))
            }
            24 => {
                let mut code = format!("do\n    local key = {}\n", self.expr(0)?);
                for _ in 0..self.byte()? {
                    writeln!(
                        code,
                        "    if key == {} then return {} end",
                        self.int()?,
                        self.branch()?
                    )?;
                }
                code.push_str("end");
                Ok((code, false))
            }
            _ => {
                self.pos -= 1;
                let expression = self.expr(0)?;
                let statement = if matches!(op, 0 | 15 | 25..=27) {
                    format!("discard({expression})")
                } else {
                    expression
                };
                Ok((statement, false))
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
        exports > 0 && (3..=256).contains(&reader.globals),
        "invalid level script header"
    );
    ensure!(
        length <= MAX_BYTES && exports <= MAX_BYTES / 4 && bytes.len() == 12 + length + 4 * exports,
        "invalid level script size"
    );
    reader.pos = 12 + length;
    let mut entries = [None; EXPORTS.len()];
    for index in 0..exports {
        let entry = reader.int()? as usize;
        ensure!(entry < length, "export address outside script");
        reader.functions.insert(entry);
        if let Some(callback) = entries.get_mut(index) {
            *callback = Some(entry);
        }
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
local engine = require("@engine")
local blocks = {}
local localCounts = {}

local function signed(value)
    return (value + 2147483648) % 4294967296 - 2147483648
end

local function multiply(lhs, rhs)
    local low = lhs % 65536
    return signed(low * rhs + (lhs - low) * (rhs % 65536))
end

local function divide(dividend, divisor)
    assert(divisor ~= 0, "integer division by zero")
    assert(dividend ~= -2147483648 or divisor ~= -1, "integer division overflow")
    local quotient = math.modf(dividend / divisor)
    return quotient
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

local function argument(slots, localCount, argumentCount, index)
    assert(index >= 0 and index < argumentCount, "argument outside script frame")
    return slots[localCount + index + 1]
end

local function readSlot(slots, index)
    local value = slots[index + 1]
    assert(value ~= nil, "read outside script frame")
    return value
end

local function writeSlot(slots, index, value)
    assert(index < #slots, "write outside script frame")
    slots[index + 1] = value
    return value
end

local function discard(value)
    return 0
end

local function releaseDetached(view, release)
    if view ~= 0 and release ~= 0 then
        return engine.free_object(view)
    end
    return view
end

local function call(entry, slots)
    local localCount = localCounts[entry]
    local argumentCount = #slots
    if localCount > 0 then
        table.move(slots, 1, argumentCount, localCount + 1)
        for index = 1, localCount do
            slots[index] = 0
        end
    end
    local pc, result = entry + 1, 0
    while pc do
        pc, result = blocks[pc](slots, localCount, argumentCount)
    end
    return result
end

"##,
    );
    for (entry, count) in locals {
        writeln!(output, "localCounts[{entry}] = {count}")?;
    }
    let mut in_block = false;
    for (pc, (line, last)) in statements {
        if starts.contains(&pc) {
            if in_block {
                writeln!(output, "    return {pc}\nend")?;
            }
            writeln!(
                output,
                "\nblocks[{pc}] = function(slots, localCount, argumentCount)"
            )?;
            in_block = true;
        }
        ensure!(in_block, "incomplete script block");
        for statement in line.lines() {
            writeln!(output, "    {statement}")?;
        }
        if last {
            output.push_str("end\n");
            in_block = false;
        }
    }
    for (name, entry) in EXPORTS.iter().zip(entries) {
        let Some(entry) = entry else {
            writeln!(output, "{name} = discard")?;
            continue;
        };
        match &reader.bytes[entry + 1..] {
            [RETURN, INT_CONST, 0, 0, 0, 0, ..] => writeln!(output, "{name} = discard")?,
            [RETURN, INT_CONST, a, b, c, d, ..] => {
                let value = i32::from_le_bytes([*a, *b, *c, *d]);
                writeln!(output, "\nfunction {name}()\n    return {value}\nend")?;
            }
            _ => writeln!(
                output,
                "\nfunction {name}(...)\n    return call({entry}, {{...}})\nend"
            )?,
        }
    }
    Ok(output)
}
