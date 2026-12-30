local engine = require("@engine")
local BACKGROUND, FOREGROUND = 0, 2
local ANIMATION_TIMER, PERIODIC = 0, 6
local FIRST_SLOT, LAST_SLOT = 6, 13

function Describe(language)
    engine.set_global(1, 4)
    engine.set_global(2, "A0A144D0-26B0-4049-A66F-7AE630965103")
    engine.set_global(0, language == 1 and "Malárie" or "Malaria")
    return 0
end

local function animate(slot, x, y, track)
    local animation = engine.create_anim(x, y, 0, {track})
    engine.insert_view(engine.bind_to_slot(animation, slot))
end

local function block(left, top, right, bottom)
    engine.insert_view(engine.create_obstacle(left, top, right, bottom))
end

function Initialize()
    local interval = 5000 + engine.rand(0, 10) * 1000
    engine.register_timer(ANIMATION_TIMER, interval, PERIODIC)
    engine.load_preface(65640)
    engine.set_music(65869, 0)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, 65639))

    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.create_image(432, 61, 65627))
    animate(6, 492, 0, 65782)
    animate(7, 0, 0, 65787)
    animate(8, 280, 0, 65784)
    animate(9, 670, 390, 65785)
    animate(10, 273, 208, 65788)
    animate(11, 235, 88, 65789)
    animate(12, 690, 320, 65783)

    block(334, 376, 395, 445)
    block(395, 354, 454, 406)
    block(120, 0, 312, 77)
    block(250, 77, 325, 108)
    block(290, 108, 353, 137)
    block(586, 237, 651, 284)
    block(313, 137, 352, 175)

    engine.insert_view(engine.create_image(0, 0, 65628))
    animate(LAST_SLOT, 0, 236, 65786)
    engine.insert_bulanci()
    return 0
end

function Timer(index)
    for slot = FIRST_SLOT, LAST_SLOT do
        engine.play_anim(engine.get_slot(slot), 0)
    end
    return 0
end

local function ignore()
    return 0
end

Shutdown = ignore
ImageNotify = ignore
Hit = ignore
HitSuccess = ignore
EnterZone = ignore
LeaveZone = ignore
Receive = ignore
Start = ignore
