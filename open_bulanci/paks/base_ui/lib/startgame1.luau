local b = require("@bulanci")
local widgets = require("@widgets")

local M = {}

local C_DISABLED = 0xcecece30
local C_UNFOCUSED = 0xcecece85
local C_PRIMARY = 0xcececeff
local C_STATIC = 0xcecece90
local WHITE = 0xffffffff
local NORMAL = 0xffffff85
local DISABLED = 0xffffff30

local WINDOW_X, WINDOW_Y = 250, 60
local ROLE, TOTAL, LOCAL, CONNECTION, CONTINUE = 0, 1, 2, 3, 4
local GROUP_TOP = { [ROLE] = 20, [TOTAL] = 105, [LOCAL] = 223, [CONNECTION] = 325 }
local MARGIN = 20
local RADIO_LEFT = WINDOW_X + MARGIN + 10
local REGION_WIDTH, REGION_HEIGHT = 185, 17
local HEADER_TO_OPTION = 25
local RADIO_SIZE, ROW_GAP, LABEL_GAP = 15, 2, 11
local CONTINUE_X, CONTINUE_Y = WINDOW_X + MARGIN, WINDOW_Y + 456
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

local GROUPS = {
  [ROLE] = { "Vytvořit", "Připojit se" },
  [TOTAL] = { "1 hráč (trénink)", "2 hráči", "3 hráči", "4 hráči" },
  [LOCAL] = { "1 hráč", "2 hráči", "3 hráči" },
  [CONNECTION] = { "Místní síť (LAN)", "Internet" },
}

local function build_controls()
  local headers, rows = {}, {}
  local height, baseline = b.font_metrics(15)
  local label_y = math.floor((RADIO_SIZE - (height or 13)) / 2) + (baseline or 11)
  for group = ROLE, CONNECTION do
    local labels = GROUPS[group]
    local header = b.node("sg1_h" .. group)
    local top = WINDOW_Y + GROUP_TOP[group]
    headers[group] = header
    b.set_pos(header, WINDOW_X + MARGIN, top + 13)
    b.set_tint(header, C_STATIC)

    local width = 0
    for _, label in ipairs(labels) do
      width = math.max(width, RADIO_SIZE + LABEL_GAP + b.measure(label, 15, 2) - 2)
    end
    for option = 1, #labels do
      local prefix = "sg1_r" .. (#rows + 1)
      local row = {
        group = group,
        option = option,
        button = b.node(prefix .. "_cb"),
        label = b.node(prefix .. "_lbl"),
        region = b.node(prefix .. "_rg"),
      }
      rows[#rows + 1] = row
      local y = top + HEADER_TO_OPTION + (option - 1) * (RADIO_SIZE + ROW_GAP)
      local gap = option < #labels and ROW_GAP or 0
      b.set_pos(row.button, RADIO_LEFT, y)
      b.set_pos(row.label, RADIO_LEFT + RADIO_SIZE + LABEL_GAP, y + label_y)
      b.set_pos(row.region, RADIO_LEFT, y)
      b.set_scale(row.region, width / REGION_WIDTH, (RADIO_SIZE + gap) / REGION_HEIGHT)
    end
  end
  return headers, rows
end

function M.attach(opts)
  local joining, total_players, local_players, internet = b.lobby_settings()
  local returning = b.local_players()
  if returning then
    joining, total_players, local_players = false, returning, returning
  end

  local background = b.node("sg1_bg")
  local width, height = b.image_size("menu/backgrounds/bg_start")
  b.set_pos(background, 800 - (width or 0), 600 - (height or 0))
  local headers, rows = build_controls()
  local active, focused_group, continue_focused, keyboard

  local function reset()
    active = joining and 2 or 1
    focused_group = ROLE
    continue_focused = false
    keyboard = false
  end

  local function update_choices()
    if not joining then
      local_players = math.min(local_players, total_players)
    end
    local visible = {
      [ROLE] = true,
      [TOTAL] = not joining,
      [LOCAL] = joining or total_players > 1,
      [CONNECTION] = joining or local_players < total_players,
    }
    local selected = {
      [ROLE] = joining and 2 or 1,
      [TOTAL] = total_players,
      [LOCAL] = local_players,
      [CONNECTION] = internet and 2 or 1,
    }
    for group = ROLE, CONNECTION do
      b.set_visible(headers[group], visible[group])
    end
    for _, row in ipairs(rows) do
      row.checked = row.option == selected[row.group]
      row.disabled = row.group == LOCAL and not joining and row.option > total_players
      row.visible = visible[row.group]
      b.set_visible(row.button, row.visible)
      b.set_visible(row.label, row.visible)
      b.set_visible(row.region, row.visible)
    end
  end
  reset()
  update_choices()

  local function select_option(row)
    if row.group == ROLE then
      joining = row.option == 2
    elseif row.group == TOTAL then
      total_players = row.option
    elseif row.group == LOCAL then
      local_players = row.option
    elseif row.group == CONNECTION then
      internet = row.option == 2
    end
    update_choices()
  end

  local function focus(index, by_keyboard)
    active = index
    focused_group = rows[index].group
    continue_focused = false
    keyboard = by_keyboard
  end

  local function step_option(direction)
    for offset = 1, #rows do
      local index = (active - 1 + direction * offset) % #rows + 1
      local row = rows[index]
      if row.visible and not row.disabled then
        focus(index, true)
        return
      end
    end
  end

  local function focus_sibling(direction)
    local group = continue_focused and CONTINUE or focused_group
    for _ = ROLE, CONTINUE do
      group = (group + direction) % (CONTINUE + 1)
      if group == CONTINUE then
        continue_focused = true
        return
      end
      for index, row in ipairs(rows) do
        if row.group == group and row.visible and row.checked then
          focus(index, false)
          return
        end
      end
    end
  end

  local function setup_route()
    local role = joining and "join" or "create"
    local network = internet and "internet" or "lan"
    return "setup/" .. role .. "/" .. total_players .. "/" .. local_players .. "/" .. network
  end

  local saved_route = setup_route()
  local function save()
    local route = setup_route()
    if route ~= saved_route then
      b.save_setup(route)
      saved_route = route
    end
  end

  local function continue_setup()
    reset()
    saved_route = setup_route()
    opts.open(saved_route)
  end

  for index, row in ipairs(rows) do
    b.on_input(row.region, "press", function()
      if b.state.active(opts.state) and row.visible and not row.disabled then
        focus(index, false)
        b.audio.play("menu/sfx/sfx_radio_click")
      end
    end)
    b.on_input(row.region, "click", function()
      if b.state.active(opts.state) and row.visible and not row.disabled then
        focus(index, false)
        select_option(row)
      end
    end)
  end

  local next_button = b.node("sg1_cont")
  local next_caption = b.node("sg1_cont_lbl")
  local next_region = b.node("sg1_cont_rg")
  local clicked = false
  local caption_height, baseline = b.font_metrics(16)
  local caption_x = CONTINUE_X + math.floor((BUTTON_W - b.measure("Dále", 16, 1)) / 2)
  local caption_y = CONTINUE_Y + math.floor((BUTTON_H - (caption_height or 16)) / 2) + (baseline or 12)
  b.set_pos(next_button, CONTINUE_X, CONTINUE_Y)
  b.set_pos(next_region, CONTINUE_X, CONTINUE_Y)
  b.on_input(next_region, "press", function()
    if not b.state.active(opts.state) or b.state.active("reading_history") then return end
    continue_focused = true
    b.audio.play("menu/sfx/sfx_icon_click")
  end)
  b.on_input(next_region, "click", function()
    if not b.state.active(opts.state) or b.state.active("reading_history") then return end
    clicked = true
    continue_setup()
  end)

  local function update_radio(row, index)
    local focused = not continue_focused and row.group == focused_group
    local hovered = b.hovered(row.region) or (keyboard and focused and active == index)
    local texture
    if not row.disabled and b.pressed(row.region) then
      texture = RADIO.pressed
    elseif row.checked then
      texture = hovered and not row.disabled and RADIO.selected_hover or RADIO.selected
    else
      texture = hovered and not row.disabled and RADIO.unselected_hover or RADIO.unselected
    end
    b.set_sprite(row.button, texture)
    b.set_tint(row.button, row.disabled and DISABLED or focused and WHITE or NORMAL)
    b.set_tint(row.label, row.disabled and C_DISABLED or focused and C_PRIMARY or C_UNFOCUSED)
  end

  b.subscribe("update", function()
    if not b.state.active(opts.state) or b.state.active("reading_history") then return end
    local pressed = b.pressed(next_region)
    local enter = widgets.default_action() and not pressed and not clicked
    clicked = false
    if b.key_pressed("tab") and not widgets.system_key() then
      local reverse = b.key_down("shiftleft") or b.key_down("shiftright")
      focus_sibling(reverse and -1 or 1)
    elseif not pressed and not widgets.system_key() and not widgets.control_key() then
      if b.key_pressed("right") or (continue_focused and b.key_pressed("down")) then
        focus_sibling(1)
      elseif b.key_pressed("left") or (continue_focused and b.key_pressed("up")) then
        focus_sibling(-1)
      elseif b.key_pressed("down") then
        step_option(1)
      elseif b.key_pressed("up") then
        step_option(-1)
      end
    end
    if enter and (continue_focused or rows[active].checked) then
      b.audio.play("menu/sfx/sfx_icon_click")
      continue_setup()
    elseif not continue_focused and (b.key_pressed("space") or enter) then
      select_option(rows[active])
    end

    for index, row in ipairs(rows) do
      if row.visible then update_radio(row, index) end
    end
    local hovered = b.hovered(next_region)
    b.set_sprite(next_button, pressed and DLG_PRESSED or hovered and DLG_HOVER or DLG_NORMAL)
    b.set_tint(next_button, continue_focused and WHITE or NORMAL)
    b.set_pos(next_caption, caption_x, caption_y + (pressed and 1 or 0))
    b.set_tint(next_caption, continue_focused and C_PRIMARY or C_UNFOCUSED)
  end)

  return { reset = reset, save = save }
end

return M
