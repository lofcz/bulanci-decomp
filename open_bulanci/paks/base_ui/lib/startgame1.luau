local b = require("@bulanci")

local M = {}

local C_DISABLED = 0xcecece30
local C_UNFOCUSED = 0xcecece85
local C_PRIMARY = 0xcececeff
local C_STATIC = 0xcecece90
local WHITE = 0xffffffff
local NORMAL = 0xffffff85
local DISABLED = 0xffffff30

local WINDOW_X, WINDOW_Y = 250, 60
local GROUP_TOP = { [0] = 20, 105, 223, 325 }
local HEADER_TO_OPTION = 25
local RADIO_SIZE, ROW_GAP, LABEL_GAP = 15, 2, 11
local CONT_Y = 456
local BUTTON_W, BUTTON_H = 82, 25

local RADIO = {
  selected = "menu/widgets/radio/radio_selected",
  unselected = "menu/widgets/radio/radio_unselected",
  selected_hover = "menu/widgets/radio/radio_selected_hover",
  unselected_hover = "menu/widgets/radio/radio_unselected_hover",
  pressed = "menu/widgets/radio/radio_active",
}
local DLG_NORMAL = "menu/widgets/dialog_button/btn_dialog_normal"
local DLG_HOVER = "menu/widgets/dialog_button/btn_dialog_hover"
local DLG_PRESSED = "menu/widgets/dialog_button/btn_dialog_pressed"

-- Canonical items in fixed order; `g` = group (0..3), `v` = value index.
local ITEMS = {
  { g = 0, v = 0, label = "Vytvořit" },
  { g = 0, v = 1, label = "Připojit se" },
  { g = 1, v = 0, label = "1 hráč (trénink)" },
  { g = 1, v = 1, label = "2 hráči" },
  { g = 1, v = 2, label = "3 hráči" },
  { g = 1, v = 3, label = "4 hráči" },
  { g = 2, v = 0, label = "1 hráč" },
  { g = 2, v = 1, label = "2 hráči" },
  { g = 2, v = 2, label = "3 hráči" },
  { g = 3, v = 0, label = "Místní síť (LAN)" },
  { g = 3, v = 1, label = "Internet" },
}

function M.attach(opts)
  opts = opts or {}

  -- ---- form state (defaults match ClientApp::new). ----
  local sm = 0           -- server mode: 0 host, 1 join
  local tp = 3           -- total players
  local lp = 3           -- local players
  local ct = 0
  local active = 1       -- canonical item index of the focused row
  local focused_group = 0
  local focused_button
  local keyboard = false

  -- ---- bottom-right background art (anchored to the window corner). ----
  local bg = b.node("sg1_bg")
  local bw, bh = b.image_size("menu/backgrounds/bg_start")
  b.set_pos(bg, 800 - (bw or 0), 600 - (bh or 0))

  local function layout()
    local is_host = sm == 0
    local visible = { [0] = true, is_host, not is_host or tp > 1, not is_host or lp < tp }
    local selected = { [0] = sm, tp - 1, lp - 1, ct }
    local rows = {}
    for i, item in ipairs(ITEMS) do
      rows[i] = {
        visible = visible[item.g],
        checked = selected[item.g] == item.v,
        disabled = is_host and item.g == 2 and item.v >= tp,
      }
    end
    return rows, visible
  end

  -- ---- persistent nodes (declared in the scene doc, toggled per frame). ----
  local header_nodes = {}
  for g = 0, 3 do
    header_nodes[g] = b.node("sg1_h" .. g)
    b.set_pos(header_nodes[g], WINDOW_X + 20, WINDOW_Y + GROUP_TOP[g] + 13)
    b.set_tint(header_nodes[g], C_STATIC)
  end

  local widths = {}
  for _, item in ipairs(ITEMS) do
    local width = RADIO_SIZE + LABEL_GAP + b.measure(item.label, 15, 2) - 2
    widths[item.g] = math.max(widths[item.g] or 0, width)
  end
  local height, baseline = b.font_metrics(15)
  local label_y = math.floor((RADIO_SIZE - (height or 13)) / 2) + (baseline or 11)
  local row_nodes = {}
  for i, item in ipairs(ITEMS) do
    row_nodes[i] = {
      cb = b.node("sg1_r" .. i .. "_cb"),
      lbl = b.node("sg1_r" .. i .. "_lbl"),
      reg = b.node("sg1_r" .. i .. "_rg"),
    }
    local row = row_nodes[i]
    local top = WINDOW_Y + GROUP_TOP[item.g] + HEADER_TO_OPTION + item.v * (RADIO_SIZE + ROW_GAP)
    local next_item = ITEMS[i + 1]
    local gap = next_item and next_item.g == item.g and ROW_GAP or 0
    b.set_pos(row.cb, 280, top)
    b.set_pos(row.lbl, 280 + RADIO_SIZE + LABEL_GAP, top + label_y)
    b.set_pos(row.reg, 280, top)
    b.set_scale(row.reg, widths[item.g] / 185, (RADIO_SIZE + gap) / 17)
  end

  -- continue button.
  local cont_sprite = b.node("sg1_cont")
  local cont_lbl = b.node("sg1_cont_lbl")
  local cont_reg = b.node("sg1_cont_rg")

  local function step(rows, dir, group)
    for offset = 1, #ITEMS do
      local i = (active - 1 + dir * offset) % #ITEMS + 1
      local row = rows[i]
      if row and row.visible and not row.disabled then
        if not group or (ITEMS[i].g ~= focused_group and row.checked) then
          focused_group = ITEMS[i].g
          focused_button = nil
          active = i
          keyboard = true
          return
        end
      end
    end
  end

  local function ensure(rows)
    local r = rows[active]
    if (not r) or (not r.visible) or r.disabled then
      for i, _ in ipairs(ITEMS) do
        local rr = rows[i]
        if rr and rr.visible and not rr.disabled then active = i; break end
      end
    end
    local has = false
    for i, item in ipairs(ITEMS) do
      local rr = rows[i]
      if rr and rr.visible and item.g == focused_group then has = true; break end
    end
    if not has then
      for i, item in ipairs(ITEMS) do
        local rr = rows[i]
        if rr and rr.visible then focused_group = item.g; break end
      end
    end
  end

  -- ---- activation (port of activate_sg1_item_kind). ----
  local function activate(item)
    local g, v = item.g, item.v
    if g == 0 then
      if v == 0 then sm = 0; lp = math.min(lp, tp) else sm = 1 end
    elseif g == 1 then
      if v == 0 then tp = 1; lp = 1; sm = 0
      elseif v == 1 then tp = 2; lp = math.min(lp, 2)
      elseif v == 2 then tp = 3; lp = math.min(lp, 3)
      elseif v == 3 then tp = 4 end
    elseif g == 2 then
      lp = v + 1
    elseif g == 3 then
      ct = v
    end
    local rows = layout()
    ensure(rows)
  end

  local function refresh_button(sprite, label, region, x, y, caption)
    local hover = b.hovered(region)
    local pressed = b.pressed(region)
    local focus = focused_button == region
    b.set_sprite(sprite, pressed and DLG_PRESSED or hover and DLG_HOVER or DLG_NORMAL)
    b.set_tint(sprite, focus and WHITE or NORMAL)
    local height, baseline = b.font_metrics(16)
    local width = b.measure(caption, 16, 1)
    b.set_pos(label, x + math.floor((BUTTON_W - width) / 2),
      y + math.floor((BUTTON_H - (height or 16)) / 2) + (baseline or 12) + (pressed and 1 or 0))
    b.set_tint(label, focus and C_PRIMARY or C_UNFOCUSED)
  end

  local function extra_button(x, caption, route)
    local parent = b.node("sg1")
    local sprite = b.sprite(parent, DLG_NORMAL)
    local label = b.text(parent, caption, 16, 1, "baseline")
    local region = b.input_region(parent, BUTTON_W, BUTTON_H)
    b.set_pos(sprite, x, WINDOW_Y + CONT_Y)
    b.set_pos(region, x, WINDOW_Y + CONT_Y)
    b.on_input(region, "press", function() focused_button = region end)
    b.on_input(region, "click", function()
      if b.state.active(opts.state) then opts.open(route) end
    end)
    return { x = x, caption = caption, sprite = sprite, label = label, region = region }
  end

  local extras = {
    extra_button(370, "Nastavení", "settings"),
    extra_button(470, "Nápověda", "help"),
    extra_button(570, "Záznam", "replay"),
  }

  local function kick_off()
    local role = sm == 0 and "create" or "join"
    local network = ct == 0 and "lan" or "internet"
    b.audio.play("menu/sfx/sfx_radio_click")
    opts.open("setup/" .. role .. "/" .. tp .. "/" .. lp .. "/" .. network)
  end

  -- ---- mouse handlers (engine edge events). ----
  for i, item in ipairs(ITEMS) do
    local rec = row_nodes[i]
    b.on_input(rec.reg, "press", function()
      if not b.state.active(opts.state) then return end
      local rows = layout()
      local r = rows[i]
      if r and r.visible and not r.disabled then
        focused_group = item.g
        focused_button = nil
        active = i
        keyboard = false
        b.audio.play("menu/sfx/sfx_radio_click")
      end
    end)
    b.on_input(rec.reg, "click", function()
      if not b.state.active(opts.state) then return end
      local rows = layout()
      local r = rows[i]
      if r and r.visible and not r.disabled then
        focused_group = item.g
        active = i
        activate(item)
      end
    end)
  end
  b.on_input(cont_reg, "press", function() focused_button = cont_reg end)
  b.on_input(cont_reg, "click", function()
    if not b.state.active(opts.state) then return end
    kick_off()
  end)

  -- ---- per-frame: keyboard, then visual refresh. ----
  b.subscribe("update", function()
    if not b.state.active(opts.state) then return end
    local rows = layout()

    if b.key_pressed("down") then step(rows, 1, false) end
    if b.key_pressed("up") then step(rows, -1, false) end
    if b.key_pressed("right") or b.key_pressed("tab") then step(rows, 1, true) end
    if b.key_pressed("left") then step(rows, -1, true) end
    if b.key_pressed("enter") and rows[active].checked then
      kick_off()
    elseif b.key_pressed("space") or b.key_pressed("enter") then
      activate(ITEMS[active])
    end
    ensure(rows)

    -- recompute after any state change, then lay out the fixed nodes.
    local headers
    rows, headers = layout()
    for g = 0, 3 do
      local node = header_nodes[g]
      b.set_visible(node, headers[g])
    end

    for i, item in ipairs(ITEMS) do
      local r = rows[i]
      local rec = row_nodes[i]
      if r and r.visible then
        b.set_visible(rec.cb, true); b.set_visible(rec.lbl, true); b.set_visible(rec.reg, true)
        local group_focused = not focused_button and item.g == focused_group
        local hovered = b.hovered(rec.reg) or (keyboard and group_focused and active == i)
        local tex
        if not r.disabled and b.pressed(rec.reg) then
          tex = RADIO.pressed
        elseif r.checked then
          tex = hovered and not r.disabled and RADIO.selected_hover or RADIO.selected
        else
          tex = hovered and not r.disabled and RADIO.unselected_hover or RADIO.unselected
        end
        b.set_sprite(rec.cb, tex)
        b.set_tint(rec.cb, r.disabled and DISABLED or group_focused and WHITE or NORMAL)
        b.set_tint(rec.lbl, r.disabled and C_DISABLED or group_focused and C_PRIMARY or C_UNFOCUSED)
      else
        b.set_visible(rec.cb, false); b.set_visible(rec.lbl, false); b.set_visible(rec.reg, false)
      end
    end

    -- continue button.
    local cy = WINDOW_Y + CONT_Y
    b.set_pos(cont_sprite, WINDOW_X + 20, cy)
    b.set_pos(cont_reg, WINDOW_X + 20, cy)
    refresh_button(cont_sprite, cont_lbl, cont_reg, WINDOW_X + 20, cy, "Dále")
    for _, button in ipairs(extras) do
      refresh_button(button.sprite, button.label, button.region, button.x, cy, button.caption)
    end

  end)

  return {
    reset = function()
      active = 1
      focused_group = 0
      focused_button = nil
      keyboard = false
    end,
  }
end

return M
