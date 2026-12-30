local b = require("@bulanci")
local menu = _G.MENU

local GLOW = "menu/widgets/menu_button/menu_button_off"
local DIM = "menu/widgets/menu_button/menu_button_on"
local FRAME_MS = 71
local LAST_FRAME = 7
local dials = {
  [0] = { icon = "menu/icons/icon_start" },
  [1] = { icon = "menu/icons/icon_history" },
  [2] = { icon = "menu/icons/icon_quit" },
}

for index = 0, 2 do
  local dial = dials[index]
  local name = "dial" .. index
  dial.image = b.node(name .. "_btn")
  dial.label = b.node(name .. "_icon")
  dial.region = b.node(name .. "_rg")
  dial.track = GLOW
  dial.frame = 0
  dial.lit = false
  b.on_input(dial.region, "click", function() menu.click(index) end)
end

local previous

local function animate(dial, selected, now)
  local glow = selected or (not menu.overlay and not menu.showing_lobby()
    and not b.state.active("closing") and b.hovered(dial.region))
  local start = previous or now
  if dial.started and now - dial.started >= LAST_FRAME * FRAME_MS then
    dial.frame = LAST_FRAME
    dial.started = nil
    start = now
  end
  if not dial.started and glow ~= dial.lit then
    dial.lit = glow
    dial.track = glow and GLOW or DIM
    dial.started = start
    if glow and not selected then b.audio.play("menu/sfx/sfx_hover") end
  end
  if dial.started then
    dial.frame = math.min(math.floor((now - dial.started) / FRAME_MS), LAST_FRAME)
  end
end

local function update_dials()
  local history = b.state.active("reading_history") or menu.overlay == "history"
  local setup = menu.showing_lobby()
  local tab = history and "history" or menu.current_sub
  local now = b.now()
  for index = 0, 2 do
    local dial = dials[index]
    local selected = tab == menu.SUB[index]
    animate(dial, selected, now)
    b.set_sprite(dial.image, dial.track, dial.frame)
    b.set_sprite(dial.label, selected and dial.icon .. "_hi" or dial.icon)
    local tint = setup and index ~= 0 and 0xffffff50 or 0xffffffff
    b.set_tint(dial.image, tint)
    b.set_tint(dial.label, tint)
  end
  previous = now
end

b.subscribe("update", update_dials)
b.subscribe("preupdate", function()
  if b.state.active("in_lobby") then update_dials() end
end)

b.on_key("s", function() menu.click(0) end)
b.on_key("h", function() menu.click(1) end)
b.on_key("k", function() menu.click(2) end)
b.on_key("x", function()
  if b.key_down("altleft") or b.key_down("altright") then
    menu.sg1.save()
    b.app.exit()
  end
end)
