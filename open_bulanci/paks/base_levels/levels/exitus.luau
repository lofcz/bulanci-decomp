local engine = require("@engine")
local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local NETWORK_STREAM = 3
local TITLE_CARD, MUSIC, CEMETERY = 65589, 65862, 65638
local SCENERY_ROLLS = 6
local NEVER_OMIT = SCENERY_ROLLS

local upperPine = {branches = 65583, omitOn = 0}
local lowerPine = {branches = 65584, omitOn = 0}
local openGrave = {
    ground = 65574, upright = 65573, depthOffset = -25,
    footprint = {
        {left = 9, top = 37, right = 145, bottom = 82},
        {left = 24, top = 78, right = 82, bottom = 111},
    },
}
local tallCross = {
    ground = 65580, upright = 65575, depthOffset = -20,
    footprint = {{left = 3, top = 146, right = 49, bottom = 184}},
}
local twinCrosses = {
    ground = 65577, upright = 65576, depthOffset = -20,
    footprint = {
        {left = 48, top = 40, right = 96, bottom = 97},
        {left = 14, top = 84, right = 56, bottom = 122},
    },
}
local woodenCross = {
    ground = 65579, upright = 65578, depthOffset = -25,
    footprint = {{left = 17, top = 45, right = 52, bottom = 85}},
}
local shrub = {
    ground = 65582, upright = 65581, depthOffset = -25,
    footprint = {{left = 17, top = 43, right = 60, bottom = 84}},
}

local TITLE, VERSION, GUID = 0, 1, 2

function Describe(language)
    engine.set_global(VERSION, 6)
    engine.set_global(GUID, "987EF758-1BD5-4954-B543-767F158B17AF")
    engine.set_global(TITLE, "Exitus")
    return 0
end

local function block(left, top, right, bottom)
    engine.insert_view(engine.create_obstacle(left, top, right, bottom))
end

local function streamBank(left, top, right, bottom)
    local bank = engine.create_obstacle(left, top, right, bottom)
    engine.insert_view(engine.enable_fire_through(bank, 1))
end

local function placeScenery(x, y, prop)
    local omitOn = prop.omitOn or NEVER_OMIT
    if engine.rand(0, SCENERY_ROLLS - 1) == omitOn then
        return
    end
    if prop.branches then
        engine.set_insert_mode(FOREGROUND)
        engine.insert_view(engine.create_image(x, y, prop.branches))
        return
    end
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(x, y, prop.ground))
    engine.set_insert_mode(DEPTH)
    local upright = engine.create_image(x, y, prop.upright)
    engine.insert_view(engine.set_order_axis(upright, prop.depthOffset))
    engine.set_insert_mode(FOREGROUND)
    for _, rect in ipairs(prop.footprint) do
        block(x + rect.left, y + rect.top, x + rect.right, y + rect.bottom)
    end
end

function Initialize()
    engine.set_global(NETWORK_STREAM, 0)
    if engine.is_net() ~= 0 then
        engine.set_global(NETWORK_STREAM, engine.strm_create_mem(4096, 4096))
        engine.set_comm_strm(engine.get_global(NETWORK_STREAM))
    end
    engine.load_preface(TITLE_CARD)
    engine.set_music(MUSIC, 0)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, CEMETERY))

    engine.set_insert_mode(FOREGROUND)
    streamBank(0, 140, 140, 175)
    streamBank(140, 110, 180, 135)
    streamBank(185, 0, 225, 50)
    streamBank(225, 0, 259, 17)
    streamBank(123, 129, 157, 150)
    streamBank(0, 175, 17, 200)

    block(343, 421, 386, 456)
    block(370, 399, 410, 430)
    block(385, 368, 441, 409)
    block(427, 349, 541, 387)
    block(541, 373, 583, 410)

    placeScenery(625, 0, upperPine)
    placeScenery(678, 250, lowerPine)
    placeScenery(404, 56, openGrave)
    placeScenery(664, 113, tallCross)
    placeScenery(82, 237, twinCrosses)
    placeScenery(294, 361, woodenCross)
    placeScenery(50, 71, shrub)

    engine.set_insert_mode(DEPTH)
    engine.insert_bulanci()
    engine.insert_vampires()
    return 0
end

function Shutdown()
    local stream = engine.get_global(NETWORK_STREAM)
    if stream ~= 0 then
        engine.set_global(NETWORK_STREAM, engine.strm_destroy(stream))
    end
    return 0
end

local function ignore()
    return 0
end

ImageNotify = ignore
Hit = ignore
HitSuccess = ignore
Timer = ignore
EnterZone = ignore
LeaveZone = ignore
Receive = ignore
Start = ignore
