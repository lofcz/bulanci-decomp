local engine = require("@engine")
local BACKGROUND, FOREGROUND = 0, 2
local WIND_TIMER, PERIODIC = 0, 6
local MIN_GUST_SECONDS, MAX_GUST_SECONDS = 5, 15
local WAIT_FOR_GUST, PLAY_ONCE = 0, 0
local FIRST_BRANCH = 6
local TITLE_CARD, MUSIC = 65640, 65869
local CLEARING, DISTANT_CANOPY, NEAR_TRUNK = 65639, 65627, 65628
local UPPER_FERN, LOWER_FERN = 65782, 65783
local LEFT_BRANCH, TOP_BRANCH, RIGHT_BRANCH = 65787, 65784, 65785
local LARGE_LEAVES, SMALL_LEAVES, NEAR_LEAVES = 65788, 65789, 65786

local branchesBehindTrunk = {
    {x = 492, y = 0, track = UPPER_FERN},
    {x = 0, y = 0, track = LEFT_BRANCH},
    {x = 280, y = 0, track = TOP_BRANCH},
    {x = 670, y = 390, track = RIGHT_BRANCH},
    {x = 273, y = 208, track = LARGE_LEAVES},
    {x = 235, y = 88, track = SMALL_LEAVES},
    {x = 690, y = 320, track = LOWER_FERN},
}
local FRONT_BRANCH = FIRST_BRANCH + #branchesBehindTrunk

local TITLE, VERSION, GUID = 0, 1, 2
local CZECH = 1

function Describe(language)
    engine.set_global(VERSION, 4)
    engine.set_global(GUID, "A0A144D0-26B0-4049-A66F-7AE630965103")
    engine.set_global(TITLE, language == CZECH and "Malárie" or "Malaria")
    return 0
end

local function addBranch(slot, x, y, track)
    local branch = engine.create_anim(x, y, WAIT_FOR_GUST, {track})
    engine.insert_view(engine.bind_to_slot(branch, slot))
end

local function block(left, top, right, bottom)
    engine.insert_view(engine.create_obstacle(left, top, right, bottom))
end

function Initialize()
    local extraSeconds = engine.rand(0, MAX_GUST_SECONDS - MIN_GUST_SECONDS)
    local gustIntervalMs = (MIN_GUST_SECONDS + extraSeconds) * 1000
    engine.register_timer(WIND_TIMER, gustIntervalMs, PERIODIC)
    engine.load_preface(TITLE_CARD)
    engine.set_music(MUSIC, 0)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, CLEARING))

    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.create_image(432, 61, DISTANT_CANOPY))
    for index, branch in ipairs(branchesBehindTrunk) do
        addBranch(FIRST_BRANCH + index - 1, branch.x, branch.y, branch.track)
    end

    block(334, 376, 395, 445)
    block(395, 354, 454, 406)
    block(120, 0, 312, 77)
    block(250, 77, 325, 108)
    block(290, 108, 353, 137)
    block(586, 237, 651, 284)
    block(313, 137, 352, 175)

    engine.insert_view(engine.create_image(0, 0, NEAR_TRUNK))
    addBranch(FRONT_BRANCH, 0, 236, NEAR_LEAVES)
    engine.insert_bulanci()
    return 0
end

function Timer(index)
    for slot = FIRST_BRANCH, FRONT_BRANCH do
        engine.play_anim(engine.get_slot(slot), PLAY_ONCE)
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
