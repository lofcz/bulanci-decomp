local b = require("@bulanci")
local widgets = require("@widgets")
local fx = require("@fx")
local cursor = require("@cursor")
local poem = require("@poem")
local startgame1 = require("@startgame1")

-- Sub-screen conditional states (one active at a time, or none).
b.state.set("sg1", false)
b.state.set("exit", false)

local SUB = { [0] = "sg1", [1] = "history", [2] = "exit" }
local CLICK_SFX = { [0] = "menu/sfx/sfx_start", [1] = "menu/sfx/sfx_history", [2] = "menu/sfx/sfx_quit" }

local M = { SUB = SUB, CLICK_SFX = CLICK_SFX, current_sub = nil, sg1 = nil }

function M.open(route)
  if M.overlay or b.state.active("reading_history") then return end
  M.overlay = route
  b.scene.push(route)
end

function M.showing_lobby()
  return b.state.active("in_lobby") or M.overlay and string.sub(M.overlay, 1, 6) == "setup/"
end

function M.close_sub()
  if M.current_sub then b.state.set(M.current_sub, false) end
  M.current_sub = nil
end

function M.click(idx)
  local history = b.state.active("reading_history")
  if history then
    if idx == 1 then return end
    b.state.set("reading_history", false)
    b.scene.pop()
  elseif idx ~= 0 and M.current_sub == "sg1" then
    M.sg1.save()
  end
  if idx == 1 then
    b.audio.play(CLICK_SFX[idx])
    M.open("history")
    return
  end
  local sub = SUB[idx]
  if not history and M.current_sub == sub then return end
  b.audio.play(CLICK_SFX[idx])
  if M.current_sub then b.state.set(M.current_sub, false) end
  b.state.set(sub, true)
  M.current_sub = sub
  if idx == 0 and M.sg1 then M.sg1.reset() end
end

_G.MENU = M
b.on_key("f1", function() M.open("help") end)
b.on_key("f2", function() M.open("settings") end)
b.on_key("r", function() M.open("replay") end)
b.on_key("escape", function()
  if widgets.system_key() then return end
  local back = M.current_sub == "exit" or b.state.active("reading_history")
  M.click(back and 0 or 2)
end)

-- Layer 4: poem scroller.
poem.mount{ parent = b.node("poem_layer") }

-- Layer 6: StartGame1 sub-screen. Its controls are declared in the scene doc
-- under the `sg1` state group (editable in the editor); this attaches the
-- behavior to those named nodes (gated by state "sg1").
M.sg1 = startgame1.attach{ state = "sg1", open = M.open }

-- Boot state: the retail CMenu ctor immediately "clicks" Start, which opens
-- StartGame1 and lights the Start dial. The matching SFX cue is played by the
-- Rust intro->menu transition (so it lands on the exact frame the menu
-- appears), so we only set the visual/sub-screen state here — no audio.
b.state.set("sg1", true)
M.current_sub = "sg1"
if M.sg1 then M.sg1.reset() end

-- Layer 7: CRuch phosphor scanlines (over the sub-screens).
fx.ruch{ parent = b.node("ruch_layer"), count = 4, width = 800, height = 600 }

-- Layer 8 (topmost): the CGunMouse software cursor.
local cursor_layer = b.node("cursor_layer")
local start_backdrop = b.node("sg1_bg")
local setup = b.node("sg1")
local exit = b.node("exit")
cursor.mount{ parent = cursor_layer }
b.subscribe("draw", function()
  local history = b.state.active("reading_history") or M.overlay == "history"
  local panel = history or M.showing_lobby()
  b.set_visible(start_backdrop, not history)
  local controls = not panel and not b.state.active("starting")
  b.set_visible(setup, controls)
  b.set_visible(exit, controls)
  b.set_visible(cursor_layer, not panel and M.overlay == nil)
  M.overlay = nil
end)
