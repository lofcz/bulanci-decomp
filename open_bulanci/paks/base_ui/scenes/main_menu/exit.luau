local b = require("@bulanci")
local M = _G.MENU
local about = {
  "    Cílem projektu Bulánci bylo vytvořit hru, která by ukázala možnosti výroby",
  "a šíření nezávislých her v prostředí internetu. Tato hra je distribuována zcela",
  "zdarma. Můžete ji libovolně kopírovat, šířit, zasílat přátelům či nabízet ke",
  "stažení.",
  "",
  "    Hra Bulánci Vám také dává možnost vytvořit si své vlastní levely",
  "prostřednictvím editoru nebo si stáhnout levely jiných hráčů z internetu.",
  "Podrobné informace o hře, odkazy na klany či oficiální přídavky ke stažení",
  "najdete na adrese www.bulanci.cz.",
  "", "",
  "    Děkujeme Vám za Vaši přízeň",
  "", "", "",
  "                                                       SleepTeam Labs",
}
local paragraph = b.node("exit_about")
local line_height = b.font_metrics(15) or 13
for i, line in ipairs(about) do
  if line ~= "" then
    local label = b.text(paragraph, line, 15, 2, "top")
    b.set_pos(label, 0, (i - 1) * line_height)
    b.set_tint(label, 0xcecece90)
  end
end

local function back()
  M.click(0)
end

local focused = "yes"
local function button(name, x, text, action)
  local image = b.node("exit_" .. name .. "_bg")
  local label = b.node("exit_" .. name)
  local region = b.node("exit_" .. name .. "_rg")
  local height, baseline = b.font_metrics(16)
  local left = x + math.floor((82 - b.measure(text, 16, 1)) / 2)
  local top = 516 + math.floor((25 - (height or 16)) / 2) + (baseline or 12)
  b.on_input(region, "press", function() focused = name end)
  b.on_input(region, "click", function()
    if b.state.active("exit") then action() end
  end)
  b.subscribe("update", function()
    if not b.state.active("exit") then return end
    local hover = b.hovered(region)
    local pressed = b.pressed(region)
    local state = pressed and "pressed" or hover and "hover" or "normal"
    b.set_sprite(image, "menu/widgets/dialog_button/btn_dialog_" .. state)
    b.set_pos(label, left, top + (pressed and 1 or 0))
    b.set_tint(image, focused == name and 0xffffffff or 0xffffff85)
    b.set_tint(label, focused == name and 0xcececeff or 0xcecece85)
  end)
end

button("yes", 270, "Konec hry", b.app.exit)
button("no", 370, "Zpět", back)

b.subscribe("update", function()
  if not b.state.active("exit") or b.state.active("reading_history") then
    focused = "yes"
    return
  end
  if b.key_pressed("left") or b.key_pressed("right") or b.key_pressed("tab") then
    focused = focused == "yes" and "no" or "yes"
  elseif b.key_pressed("enter") and focused == "no" then
    back()
  elseif b.key_pressed("enter") or b.key_pressed("y") or b.key_pressed("a") then
    b.app.exit()
  elseif b.key_pressed("n") then
    back()
  end
end)
