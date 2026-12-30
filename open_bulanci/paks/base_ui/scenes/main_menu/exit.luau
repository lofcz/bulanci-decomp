local b = require("@bulanci")
local M = _G.MENU
local function back()
  M.click(0)
end

local function button(name, x, text, action)
  local image = b.node("exit_" .. name .. "_bg")
  local label = b.node("exit_" .. name)
  local region = b.node("exit_" .. name .. "_rg")
  local height, baseline = b.font_metrics(16)
  b.set_pos(label, x + math.floor((82 - b.measure(text, 16, 1)) / 2),
    516 + math.floor((25 - (height or 16)) / 2) + (baseline or 12))
  b.on_input(region, "click", function()
    if b.state.active("exit") then action() end
  end)
  b.subscribe("update", function()
    if not b.state.active("exit") then return end
    local hover = b.hovered(region)
    local state = hover and "hover" or "normal"
    b.set_sprite(image, "menu/widgets/dialog_button/btn_dialog_" .. state)
    b.set_tint(image, hover and 0xffffffff or 0xffffff85)
    b.set_tint(label, hover and 0xffffffff or 0xcececeff)
  end)
end

button("yes", 270, "Konec hry", b.app.exit)
button("no", 370, "Zpět", back)

b.subscribe("update", function()
  if not b.state.active("exit") then return end
  if b.key_pressed("enter") or b.key_pressed("y") or b.key_pressed("a") then
    b.app.exit()
  elseif b.key_pressed("n") then
    back()
  end
end)
