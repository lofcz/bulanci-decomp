local engine = require("@engine")
local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local NETWORK_STREAM = 3
local TITLE_CARD, MUSIC, CEMETERY = 65589, 65862, 65638
local UPPER_PINE, LOWER_PINE = 65583, 65584
local VARIANTS = 6

local openGrave = {ground = 65574, upright = 65573, depth = -25}
local tallCross = {ground = 65580, upright = 65575, depth = -20}
local twinCrosses = {ground = 65577, upright = 65576, depth = -20}
local woodenCross = {ground = 65579, upright = 65578, depth = -25}
local shrub = {ground = 65582, upright = 65581, depth = -25}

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

local function appearsIn(variants)
    local roll = engine.rand(0, VARIANTS - 1)
    return roll >= VARIANTS - variants
end

local function foliage(x, y, image)
    if appearsIn(VARIANTS - 1) then
        engine.set_insert_mode(FOREGROUND)
        engine.insert_view(engine.create_image(x, y, image))
    end
end

local function scenery(x, y, object, bounds)
    if not appearsIn(VARIANTS) then
        return
    end
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(x, y, object.ground))
    engine.set_insert_mode(DEPTH)
    engine.insert_view(engine.set_order_axis(engine.create_image(x, y, object.upright), object.depth))
    engine.set_insert_mode(FOREGROUND)
    for _, rect in ipairs(bounds) do
        block(rect[1], rect[2], rect[3], rect[4])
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

    foliage(625, 0, UPPER_PINE)
    foliage(678, 250, LOWER_PINE)
    scenery(404, 56, openGrave, {{413, 93, 549, 138}, {428, 134, 486, 167}})
    scenery(664, 113, tallCross, {{667, 259, 713, 297}})
    scenery(82, 237, twinCrosses, {{130, 277, 178, 334}, {96, 321, 138, 359}})
    scenery(294, 361, woodenCross, {{311, 406, 346, 446}})
    scenery(50, 71, shrub, {{67, 114, 110, 155}})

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
