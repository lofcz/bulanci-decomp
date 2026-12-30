local b = require("@bulanci")

local M = {}

local TRAIL_LENGTH = 30
local SAMPLE_PERIOD_MS = 10
local STORED_FRAME_MS = 85
local RETICLE_SIZE = 75
local RETICLE_CENTER = math.floor(RETICLE_SIZE / 2)
local SCREEN_W, SCREEN_H = 800, 600
local DOT_ORIGIN_X, DOT_ORIGIN_Y = 2, 3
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

  local track, frame = 1, 0
  local track_start, last_sample
  local trail_x = table.create(TRAIL_LENGTH)
  local trail_y = table.create(TRAIL_LENGTH)
  local next_sample = 1
  local target_x, target_y
  local offset_x, offset_y = DOT_ORIGIN_X, DOT_ORIGIN_Y
  local pending_x, pending_y = offset_x, offset_y
  local rng = 1

  local function advance_track(now)
    track_start = track_start or now
    local atlas = atlases[track]
    local duration = (atlas.count + 1) * STORED_FRAME_MS
    while frame < atlas.count do
      local next_time = math.floor((frame + 1) * duration / atlas.count)
      if now - track_start < next_time then break end
      frame += 1
      local motion = atlas.motion[frame]
      if motion then
        pending_x += motion.dx
        pending_y += motion.dy
      end
      if frame == atlas.count then
        rng = (rng * 214013 + 2531011) % 4294967296
        local roll = bit32.band(bit32.rshift(rng, 16), 0x7fff)
        track = 1 + math.floor(roll * #TRACKS / 32768)
        frame = 0
        track_start = now
        break
      end
    end
  end

  local function sample_pointer(now, x, y)
    last_sample = last_sample or now
    if now - last_sample < SAMPLE_PERIOD_MS then return end
    last_sample += SAMPLE_PERIOD_MS
    trail_x[next_sample], trail_y[next_sample] = x, y
    next_sample = next_sample % TRAIL_LENGTH + 1
    target_x, target_y = trail_x[next_sample], trail_y[next_sample]
  end

  b.subscribe("draw", function()
    local x, y = b.pointer()
    x = math.clamp(math.floor(x + 0.5), 0, SCREEN_W - 1)
    y = math.clamp(math.floor(y + 0.5), 0, SCREEN_H - 1)
    local now = b.now()
    advance_track(now)
    if target_x then
      offset_x, offset_y = pending_x, pending_y
    end
    sample_pointer(now, x, y)
    local atlas = atlases[track]
    if target_x and atlas.count > 0 then
      b.set_sprite(dot, TRACKS[track], frame)
      b.set_pos(dot, target_x + offset_x - atlas.ox, target_y + offset_y - atlas.oy)
      b.set_visible(dot, true)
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
