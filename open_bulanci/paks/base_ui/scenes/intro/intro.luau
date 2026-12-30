local b = require("@bulanci")

local splash = b.node("intro_splash")
local w, h = b.image_size("menu/intro/intro_splash")
if splash and w and h then
  b.set_pos(splash, math.floor((800 - w) * 0.5), math.floor((600 - h) * 0.5))
end

local dismissed = false
local function dismiss()
  if dismissed then return end
  dismissed = true
  b.scene.pop()
end

b.after(4000, dismiss)

local hit = b.input_region(b.ROOT, 800, 600)
b.on_input(hit, "press", dismiss)

return {
  key = function(key)
    local system = b.key_down("altleft") or b.key_down("altright")
    if not system then
      if key == "tab" then return end
      if key == "enter" and not b.key_down("controlleft") and not b.key_down("controlright") then return end
    end
    dismiss()
  end,
}
