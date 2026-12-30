local b = require("@bulanci")

local M = {}

local FADE_STEP_MS = 120
local FADED_VOLUME, FULL_VOLUME = 70, 100
local MAX_PAUSE_MS = 4000
local FLASH_MS = 100

function M.ruch(opts)
  opts = opts or {}
  local parent = opts.parent or b.ROOT
  local width = opts.width or 800
  local height = opts.height or 600
  local color = opts.color or 0x3f3f3fff
  local lines = {}
  for i = 1, opts.count or 4 do
    local node = b.quad(parent, 1, height, color)
    if opts.state then b.set_state_mask(node, b.state_bit(opts.state)) end
    b.set_pos(node, b.rand(0, width - 1), 0)
    b.set_visible(node, false)
    lines[i] = {node = node, delay = b.rand(0, MAX_PAUSE_MS), visible = false}
  end

  local volume = FADED_VOLUME
  local last_step
  local enabled = false
  local was_fading = false
  b.subscribe("preupdate", function()
    local now = b.now()
    last_step = last_step or now
    local fading = b.state.active("history_playing") or b.state.active("closing")
    if fading ~= was_fading and (volume == FULL_VOLUME or volume == FADED_VOLUME) then
      last_step = now - b.dt()
    end
    was_fading = fading
    local steps = math.floor((now - last_step) / FADE_STEP_MS)
    last_step += steps * FADE_STEP_MS
    if fading then
      volume = math.max(FADED_VOLUME, volume - steps)
      if enabled then
        for _, line in ipairs(lines) do
          b.set_visible(line.node, false)
          line.visible = false
        end
        enabled = false
      end
      return
    end

    volume = math.min(FULL_VOLUME, volume + steps)
    if volume < FULL_VOLUME then return end
    if not enabled then
      enabled = true
      for _, line in ipairs(lines) do
        line.next_time = now + line.delay
      end
    end
    for i = #lines, 1, -1 do
      local line = lines[i]
      while now >= line.next_time do
        if line.visible then
          line.delay = b.rand(0, MAX_PAUSE_MS)
          b.set_pos(line.node, b.rand(0, width - 1), 0)
        else
          line.delay = FLASH_MS
        end
        line.visible = not line.visible
        b.set_visible(line.node, line.visible)
        line.next_time += line.delay
      end
    end
  end)
end

return M
