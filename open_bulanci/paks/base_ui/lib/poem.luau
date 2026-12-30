local b = require("@bulanci")

local M = {}

local RECT_X = 10
local RECT_Y = 384
local RECT_W = 205
local RECT_H = 166
local LINE_H = 13
local SPACING = 1
local PITCH = LINE_H + 1
local SCROLL_MS, DELAY_MS = 120, 3000

local function parse_line(raw)
  local rest = raw:match("^%[CENTER%] ?(.*)$")
  if rest then return { text = rest, align = "center" } end
  rest = raw:match("^%[RIGHT%] ?(.*)$")
  if rest then return { text = rest, align = "right" } end
  return { text = raw, align = "left" }
end

-- Split on "\n" with Rust `str::lines()` semantics (a single trailing
-- newline does not yield a final empty line; blank stanza lines are kept).
local function split_lines(s)
  local out = {}
  local start = 1
  while true do
    local nl = s:find("\n", start, true)
    if not nl then
      table.insert(out, s:sub(start))
      break
    end
    table.insert(out, s:sub(start, nl - 1))
    start = nl + 1
  end
  for i, l in ipairs(out) do out[i] = (l:gsub("\r$", "")) end
  if #out > 0 and out[#out] == "" and s:sub(-1) == "\n" then
    out[#out] = nil
  end
  return out
end

function M.load()
  local poems = {}
  for i = 0, 12 do
    local txt = b.read_text("poems/poem_" .. i .. ".txt")
    if txt then
      local lines = {}
      for _, raw in ipairs(split_lines(txt)) do
        table.insert(lines, parse_line(raw))
      end
      table.insert(poems, lines)
    end
  end
  return poems
end

-- opts: { parent, state }
function M.mount(opts)
  opts = opts or {}
  local parent = b.group(opts.parent or b.ROOT)
  if opts.state then b.set_state_mask(parent, b.state_bit(opts.state)) end

  local poems = M.load()
  if #poems == 0 then return parent end

  local scroll_y, height
  local nodes = {}

  local function build()
    for _, row in ipairs(nodes) do b.remove(row.node) end
    nodes = {}
    local poem = poems[b.rand(0, #poems - 1) + 1]
    local width = 0
    for _, line in ipairs(poem) do
      line.width = math.max(0, b.measure(line.text, LINE_H, SPACING) - SPACING)
      width = math.max(width, line.width)
    end
    scroll_y = RECT_Y + RECT_H
    height = (#poem - 1) * PITCH + LINE_H
    local left = RECT_X + math.modf((RECT_W - width) / 2)
    for i, line in ipairs(poem) do
      local x = left
      if line.align == "center" then
        x = left + math.floor((width - line.width) / 2)
      elseif line.align == "right" then
        x = left + width - line.width
      end
      local node = b.text(parent, line.text, LINE_H, SPACING, "poem")
      b.set_tint(node, 0xb0b0b0ff)
      nodes[i] = {node = node, x = x}
    end
  end

  local function reposition()
    for i, row in ipairs(nodes) do
      local y = scroll_y + (i - 1) * PITCH
      b.set_pos(row.node, row.x, y)
      b.set_visible(row.node, y + LINE_H > RECT_Y and y < RECT_Y + RECT_H)
    end
  end

  build()
  reposition()
  local wait = DELAY_MS / SCROLL_MS
  b.on_fixed(SCROLL_MS, function(steps)
    local skipped = math.min(wait, steps)
    wait -= skipped
    for _ = skipped + 1, steps do
      scroll_y -= 1
      if scroll_y + height <= RECT_Y then build() end
    end
    reposition()
  end)

  return parent
end

return M
