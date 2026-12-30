local b = require("@bulanci")
local widgets = require("@widgets")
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

local image = b.node("exit_button_bg")
local label = b.node("exit_button")
local region = b.node("exit_button_rg")
local height, baseline = b.font_metrics(16)
local left = 270 + math.floor((82 - b.measure("Konec hry", 16, 1)) / 2)
local top = 516 + math.floor((25 - (height or 16)) / 2) + (baseline or 12)

local function active()
  return b.state.active("exit") and not b.state.active("reading_history")
end

b.on_input(region, "click", function()
  if active() then b.app.exit() end
end)

b.subscribe("update", function()
  if not active() then return end
  local pressed = b.pressed(region)
  local state = pressed and "pressed" or b.hovered(region) and "hover" or "normal"
  b.set_sprite(image, "menu/widgets/dialog_button/btn_dialog_" .. state)
  b.set_pos(label, left, top + (pressed and 1 or 0))
  if not pressed and widgets.default_action() then b.app.exit() end
end)
