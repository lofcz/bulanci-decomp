local engine = require("@engine")
local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local NETWORK_STREAM = 3

function Describe(language)
    engine.set_global(1, 6)
    engine.set_global(2, "987EF758-1BD5-4954-B543-767F158B17AF")
    engine.set_global(0, "Exitus")
    return 0
end

local function block(left, top, right, bottom)
    engine.insert_view(engine.create_obstacle(left, top, right, bottom))
end

local function streamBank(left, top, right, bottom)
    local bank = engine.create_obstacle(left, top, right, bottom)
    engine.insert_view(engine.enable_fire_through(bank, 1))
end

local function foliage(x, y, image)
    if engine.rand(0, 5) ~= 0 then
        engine.set_insert_mode(FOREGROUND)
        engine.insert_view(engine.create_image(x, y, image))
    end
end

local function scenery(x, y, base, upright, depth, bounds)
    if engine.rand(0, 5) == 6 then
        return
    end
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(x, y, base))
    engine.set_insert_mode(DEPTH)
    engine.insert_view(engine.set_order_axis(engine.create_image(x, y, upright), depth))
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
    engine.load_preface(65589)
    engine.set_music(65862, 0)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, 65638))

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

    foliage(625, 0, 65583)
    foliage(678, 250, 65584)
    scenery(404, 56, 65574, 65573, -25, {{413, 93, 549, 138}, {428, 134, 486, 167}})
    scenery(664, 113, 65580, 65575, -20, {{667, 259, 713, 297}})
    scenery(82, 237, 65577, 65576, -20, {{130, 277, 178, 334}, {96, 321, 138, 359}})
    scenery(294, 361, 65579, 65578, -25, {{311, 406, 346, 446}})
    scenery(50, 71, 65582, 65581, -25, {{67, 114, 110, 155}})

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
