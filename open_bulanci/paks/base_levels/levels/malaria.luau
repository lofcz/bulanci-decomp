local engine = require("@engine")
local BACKGROUND, FOREGROUND = 0, 2
local WIND_TIMER, PERIODIC = 0, 6
local FIRST_BRANCH, LAST_BRANCH = 6, 13
local TITLE_CARD, MUSIC = 65640, 65869
local CLEARING, CANOPY, TREE_TRUNK = 65639, 65627, 65628
local UPPER_FERN, LOWER_FERN = 65782, 65783
local LEFT_BRANCH, TOP_BRANCH, RIGHT_BRANCH = 65787, 65784, 65785
local LARGE_LEAVES, SMALL_LEAVES, NEAR_LEAVES = 65788, 65789, 65786

local TITLE, VERSION, GUID = 0, 1, 2
local CZECH = 1

function Describe(language)
    engine.set_global(VERSION, 4)
    engine.set_global(GUID, "A0A144D0-26B0-4049-A66F-7AE630965103")
    engine.set_global(TITLE, language == CZECH and "Malárie" or "Malaria")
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
    local interval = (5 + engine.rand(0, 10)) * 1000
    engine.register_timer(WIND_TIMER, interval, PERIODIC)
    engine.load_preface(TITLE_CARD)
    engine.set_music(MUSIC, 0)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, CLEARING))

    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.create_image(432, 61, CANOPY))
    animate(FIRST_BRANCH, 492, 0, UPPER_FERN)
    animate(7, 0, 0, LEFT_BRANCH)
    animate(8, 280, 0, TOP_BRANCH)
    animate(9, 670, 390, RIGHT_BRANCH)
    animate(10, 273, 208, LARGE_LEAVES)
    animate(11, 235, 88, SMALL_LEAVES)
    animate(12, 690, 320, LOWER_FERN)

    block(334, 376, 395, 445)
    block(395, 354, 454, 406)
    block(120, 0, 312, 77)
    block(250, 77, 325, 108)
    block(290, 108, 353, 137)
    block(586, 237, 651, 284)
    block(313, 137, 352, 175)

    engine.insert_view(engine.create_image(0, 0, TREE_TRUNK))
    animate(LAST_BRANCH, 0, 236, NEAR_LEAVES)
    engine.insert_bulanci()
    return 0
end

function Timer(index)
    for slot = FIRST_BRANCH, LAST_BRANCH do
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
