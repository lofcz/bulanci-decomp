local b = require("@bulanci")

local M = {}

local RETICLE_SIZE = 75
local RETICLE_CENTER = math.floor(RETICLE_SIZE / 2)
local SCREEN_W, SCREEN_H = 800, 600
local DOT_TINT = 0xffffff64
local RETICLE_TINT = 0xffffff80
local LINE_TINT = 0xff000080
local TRACKS = {
  "menu/cursor/cursor_idle_a",
  "menu/cursor/cursor_idle_b",
  "menu/cursor/cursor_idle_c",
}

local function place_arm(arm, x, y, width, height)
  local visible = width > 0 and height > 0
  b.set_visible(arm, visible)
  if visible then
    b.set_pos(arm, x, y)
    b.set_scale(arm, width, height)
  end
end

function M.mount(opts)
  opts = opts or {}
  local parent = b.group(opts.parent or b.ROOT)
  local atlases = {}
  for i, path in ipairs(TRACKS) do
    atlases[i] = b.atlas(path) or { count = 0 }
  end

  local dot = b.sprite(parent, TRACKS[1], 0)
  b.set_tint(dot, DOT_TINT)
  b.set_visible(dot, false)

  local left = b.quad(parent, 1, 1, LINE_TINT)
  local right = b.quad(parent, 1, 1, LINE_TINT)
  local top = b.quad(parent, 1, 1, LINE_TINT)
  local bottom = b.quad(parent, 1, 1, LINE_TINT)
  local reticle = b.sprite(parent, "menu/cursor/cursor_reticle", 0)
  b.set_tint(reticle, RETICLE_TINT)

  b.subscribe("draw", function()
    local x, y = b.pointer()
    x = math.clamp(math.floor(x + 0.5), 0, SCREEN_W - 1)
    y = math.clamp(math.floor(y + 0.5), 0, SCREEN_H - 1)
    local track, frame, dot_x, dot_y = b.cursor_dot()
    local atlas = atlases[track]
    local visible = atlas ~= nil and atlas.count > 0
    b.set_visible(dot, visible)
    if visible then
      b.set_sprite(dot, TRACKS[track], frame)
      b.set_pos(dot, dot_x - atlas.ox, dot_y - atlas.oy)
    end

    local x1, y1 = x - RETICLE_CENTER, y - RETICLE_CENTER
    local x2, y2 = x1 + RETICLE_SIZE, y1 + RETICLE_SIZE
    place_arm(left, 0, y, x1, 1)
    place_arm(right, x2, y, SCREEN_W - x2, 1)
    place_arm(top, x, 0, 1, y1)
    place_arm(bottom, x, y2, 1, SCREEN_H - y2)
    b.set_pos(reticle, x1, y1)
  end)

  return parent
end

return M
