local engine = require("@engine")
local get, set = engine.get_global, engine.set_global

local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local PLAY_ON_SHOW, PAUSED_PERIODIC = 1, 7
local HOST, NO_SLOT = 1, 255
local LEFT, RIGHT, BULLET = 0, 1, 1

local LAYOUT, DEAD_ANIMALS = 3, 4
local ROCK_X, ROCK_Y, MOUSE_TRACK, MOUSE_TARGET = 5, 6, 7, 8
local LEFT_COUNT, RIGHT_COUNT, MOUSE_HIDDEN, NETWORK_STREAM = 9, 10, 11, 12

local BIRD, BIRD_TARGET, RABBIT, RABBIT_TARGET = 4, 5, 6, 7
local BUTTERFLY, MOUSE, EXPOSED_MOUSE = 8, 9, 10
local BIRD_DEAD, RABBIT_DEAD, MOUSE_DEAD = 1, 2, 4

local TITLE_CARD, MUSIC, SOUNDS = 65848, 65868, 65537
local MEADOW, FALLEN_LOG, ROCKS = 65619, 65609, 65606
local TOADSTOOL, DOORSTEP, NEST_BUSH, BERRY_BUSH = 65642, 65643, 65607, 65608
local rabbitTracks = {65759, 65760, 65761, 65763, 65762}
local birdTracks = {65775, 65776, 65777, 65779, 65778}
local butterflyTracks = {65764, 65765, 65766}
local mouseTracks = {
    65767, 65768, 65769, 65770,
    65771, 65772, 65773, 65774,
}
local CHIRP, DEATH = 1, 4
local CHIRP_SOUND, RABBIT_HIT_SOUND, BIRD_HIT_SOUND = 0, 1, 2
local MOUSE_HIT_SOUND, MOUSE_SHOT_SOUND = 3, 4

local MOUSE_TIMER = 0
local LEFT_ZONE, RIGHT_ZONE = 0, 1
local FACE_RIGHT, FACE_LEFT, TRACKS_PER_SIDE = 0, 1, 4
local PEEK, HIDE, SHOOT = 0, 1, 2
local HIT_ANIMAL, MOUSE_PEEK, MOUSE_SHOOT, MOUSE_HIDE = 0, 1, 2, 3

local TITLE, VERSION, GUID = 0, 1, 2
local CZECH = 1

function Describe(language)
    set(VERSION, 1)
    set(GUID, "0DDB62C1-2E2E-430c-A914-73AD2669796A")
    set(TITLE, language == CZECH and "Na dobrou noc" or "Bedtime story")
    return 0
end

local function obstacle(x, y, left, top, right, bottom)
    return engine.set_position(engine.create_obstacle(left, top, right, bottom), x, y)
end

local function placeLog(x, y)
    if engine.rand(0, 7) == 0 then
        return
    end
    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.bind_to_slot(obstacle(x, y, 79, 50, 112, 80), RABBIT_TARGET))
    engine.insert_view(obstacle(x, y, 2, 58, 23, 108))
    engine.insert_view(obstacle(x, y, 23, 44, 42, 108))
    engine.insert_view(obstacle(x, y, 42, 28, 66, 91))
    engine.insert_view(obstacle(x, y, 66, 14, 87, 69))
    engine.insert_view(obstacle(x, y, 87, 0, 134, 42))

    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(x, y, FALLEN_LOG))
    local rabbit = engine.create_anim(x + 49, y - 15, PLAY_ON_SHOW, rabbitTracks)
    engine.bind_to_slot(rabbit, RABBIT)
    engine.insert_view(rabbit)
end

local function placeRocks(x, y, rightEdge)
    if engine.rand(0, 9) == 0 then
        return
    end
    set(ROCK_X, x)
    set(ROCK_Y, y)
    set(MOUSE_TRACK, PEEK)
    set(LEFT_COUNT, 0)
    set(RIGHT_COUNT, 0)
    set(MOUSE_HIDDEN, 0)
    if engine.is_server() ~= 0 then
        engine.define_simple_trace_area(LEFT_ZONE, 0, y - 3, x, y + 27)
        engine.define_simple_trace_area(RIGHT_ZONE, x + 66, y - 3, rightEdge, y + 27)
        engine.register_timer(MOUSE_TIMER, 0, PAUSED_PERIODIC)
    end

    engine.set_insert_mode(FOREGROUND)
    local target = obstacle(x, y, 36, 0, 45, 14)
    set(MOUSE_TARGET, target)
    engine.insert_view(target)
    engine.insert_view(obstacle(x, y, 5, 0, 36, 58))
    engine.insert_view(obstacle(x, y, 36, 14, 59, 58))

    engine.set_insert_mode(DEPTH)
    engine.insert_view(engine.set_order_axis(engine.create_image(x, y, ROCKS), -25))
    local mouse = engine.create_anim(x + 17, y - 29, PLAY_ON_SHOW, mouseTracks)
    engine.bind_to_slot(engine.set_order_axis(mouse, 35), MOUSE)
    engine.insert_view(mouse)
end

local function placeHouse(x, y)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(x + 8, y + 141, DOORSTEP))
    engine.set_insert_mode(DEPTH)
    local house = engine.set_order_axis(engine.create_image(x, y, TOADSTOOL), -39)
    engine.insert_view(engine.set_obstacle_bounds(house, 27, 180, 180, 216))

    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(obstacle(x, y, 27, 97, 175, 133))
    local butterfly = engine.create_anim(x + 50, y + 50, PLAY_ON_SHOW, butterflyTracks)
    engine.bind_to_slot(butterfly, BUTTERFLY)
    engine.insert_view(engine.set_anim_stop_frame(butterfly, 1))
end

local function placeNest(x, y)
    if engine.rand(0, 7) == 0 then
        return
    end
    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.bind_to_slot(obstacle(x, y, 106, 20, 122, 36), BIRD_TARGET))
    engine.insert_view(obstacle(x, y, 7, 35, 63, 83))
    engine.insert_view(obstacle(x, y, 63, 55, 134, 98))
    engine.insert_view(obstacle(x, y, 49, 20, 93, 35))

    engine.set_insert_mode(DEPTH)
    engine.insert_view(engine.set_order_axis(engine.create_image(x, y, NEST_BUSH), -25))
    local bird = engine.create_anim(x + 82, y + 1, PLAY_ON_SHOW, birdTracks)
    engine.bind_to_slot(engine.set_order_axis(bird, 50), BIRD)
    engine.insert_view(bird)
end

local function placeBush(x, y)
    if engine.rand(0, 6) ~= 0 then
        engine.set_insert_mode(DEPTH)
        local bush = engine.set_order_axis(engine.create_image(x, y, BERRY_BUSH), -40)
        engine.insert_view(engine.set_obstacle_bounds(bush, 9, 23, 90, 60))
    end
end

function Initialize()
    set(NETWORK_STREAM, 0)
    if engine.is_net() ~= 0 then
        set(NETWORK_STREAM, engine.strm_create_mem(1024, 1024))
        engine.set_comm_strm(get(NETWORK_STREAM))
    end
    set(DEAD_ANIMALS, 0)
    engine.load_preface(TITLE_CARD)
    engine.set_music(MUSIC, SOUNDS)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, MEADOW))

    local layout = engine.rand(0, 1)
    set(LAYOUT, layout)
    if layout == 1 then
        placeLog(195, 364)
        placeRocks(124, 283, 580)
        placeHouse(309, 50)
        placeNest(576, 245)
        placeBush(67, 85)
    else
        placeLog(568, 360)
        placeRocks(227, 103, 800)
        placeHouse(417, 113)
        placeNest(154, 306)
        placeBush(61, 127)
    end
    engine.insert_bulanci()
    return 0
end

function Shutdown()
    local stream = get(NETWORK_STREAM)
    if stream ~= 0 then
        set(NETWORK_STREAM, engine.strm_destroy(stream))
    end
    return 0
end

local function broadcast(message, value)
    if engine.is_net() == HOST then
        local stream = get(NETWORK_STREAM)
        engine.strm_set_size(stream, 0)
        engine.strm_write(stream, message, 1)
        engine.strm_write(stream, value, 1)
        engine.strm_send(stream)
    end
end

local function isAlive(flag)
    return bit32.band(get(DEAD_ANIMALS), flag) == 0
end

local function animateMouse(side, action)
    local y = get(ROCK_Y) - (side == FACE_RIGHT and 25 or 30)
    engine.set_position(engine.get_slot(MOUSE), get(ROCK_X) + 13, y)
    local track = side * TRACKS_PER_SIDE + action
    set(MOUSE_TRACK, track)
    engine.set_anim(engine.get_slot(MOUSE), track, PLAY_ON_SHOW)
end

local function peek(side)
    if engine.is_server() ~= 0 and get(MOUSE_HIDDEN) == 0 then
        return
    end
    animateMouse(side, PEEK)
    set(MOUSE_HIDDEN, 0)
    broadcast(MOUSE_PEEK, side)
end

local function shoot(side)
    animateMouse(side, SHOOT)
    local x, y = get(ROCK_X), get(ROCK_Y) + 10
    if side == FACE_LEFT then
        engine.fire_shot(x - 10, y, LEFT, MOUSE, BULLET)
    else
        engine.fire_shot(x + 65, y, RIGHT, MOUSE, BULLET)
    end
    engine.play_slot_sound(MOUSE_SHOT_SOUND, MOUSE)
    if engine.is_server() ~= 0 then
        engine.bind_to_slot(get(MOUSE_TARGET), EXPOSED_MOUSE)
        broadcast(MOUSE_SHOOT, side)
    end
end

local function hide(side)
    animateMouse(side, HIDE)
    if engine.is_server() ~= 0 then
        engine.bind_to_slot(get(MOUSE_TARGET), NO_SLOT)
        broadcast(MOUSE_HIDE, side)
    end
end

local function advanceMouse()
    local track = get(MOUSE_TRACK)
    local side = track < TRACKS_PER_SIDE and FACE_RIGHT or FACE_LEFT
    local action = track % TRACKS_PER_SIDE
    if action == HIDE then
        set(MOUSE_HIDDEN, 1)
        if engine.is_server() ~= 0 then
            engine.set_timer_delay(MOUSE_TIMER, engine.rand(3, 15) * 1000)
            engine.resume_timer(MOUSE_TIMER)
        end
    elseif engine.is_server() ~= 0 then
        local targets = get(side == FACE_LEFT and LEFT_COUNT or RIGHT_COUNT)
        if action == SHOOT or targets < 1 then
            hide(side)
        else
            shoot(side)
        end
    end
end

function ImageNotify(slot, marker)
    if slot == BIRD and isAlive(BIRD_DEAD) then
        local track = engine.rand(0, DEATH - 1)
        if track == CHIRP then
            engine.play_slot_sound(CHIRP_SOUND, BIRD)
        end
        engine.set_anim(engine.get_slot(BIRD), track, PLAY_ON_SHOW)
    elseif slot == RABBIT and isAlive(RABBIT_DEAD) then
        engine.set_anim(engine.get_slot(RABBIT), engine.rand(0, DEATH - 1), PLAY_ON_SHOW)
    elseif slot == BUTTERFLY then
        engine.set_anim(engine.get_slot(BUTTERFLY), engine.rand(0, #butterflyTracks - 1), PLAY_ON_SHOW)
    elseif slot == MOUSE and isAlive(MOUSE_DEAD) then
        advanceMouse()
    end
    return 0
end

local function hitAnimal(target)
    if target == BIRD_TARGET or target == RABBIT_TARGET then
        local bird = target == BIRD_TARGET
        local slot = bird and BIRD or RABBIT
        set(DEAD_ANIMALS, bit32.bor(get(DEAD_ANIMALS), bird and BIRD_DEAD or RABBIT_DEAD))
        engine.bind_to_slot(engine.get_slot(target), NO_SLOT)
        engine.set_anim(engine.get_slot(slot), DEATH, PLAY_ON_SHOW)
        engine.play_slot_sound(bird and BIRD_HIT_SOUND or RABBIT_HIT_SOUND, slot)
    elseif target == EXPOSED_MOUSE then
        set(DEAD_ANIMALS, bit32.bor(get(DEAD_ANIMALS), MOUSE_DEAD))
        engine.bind_to_slot(get(MOUSE_TARGET), NO_SLOT)
        set(MOUSE_TRACK, get(MOUSE_TRACK) + 1)
        engine.set_anim(engine.get_slot(MOUSE), get(MOUSE_TRACK), PLAY_ON_SHOW)
        engine.play_slot_sound(MOUSE_HIT_SOUND, MOUSE)
    else
        return
    end
    broadcast(HIT_ANIMAL, target)
end

function Hit(victim, attacker, direction)
    if engine.is_server() ~= 0 then
        hitAnimal(victim)
    end
    return 0
end

function Timer(index)
    if index == MOUSE_TIMER then
        engine.suspend_timer(index)
        peek(engine.rand(FACE_RIGHT, FACE_LEFT))
    end
    return 0
end

function EnterZone(zoneId, actorSlot)
    if isAlive(MOUSE_DEAD) then
        local count = zoneId == LEFT_ZONE and LEFT_COUNT or RIGHT_COUNT
        set(count, get(count) + 1)
        if engine.rand(0, 3) == 0 then
            peek(zoneId == LEFT_ZONE and FACE_LEFT or FACE_RIGHT)
        end
    end
    return 0
end

function LeaveZone(zoneId, actorSlot)
    if isAlive(MOUSE_DEAD) then
        local count = zoneId == LEFT_ZONE and LEFT_COUNT or RIGHT_COUNT
        set(count, get(count) - 1)
    end
    return 0
end

function Receive(stream)
    local message = engine.strm_read(stream, 1)
    if message == HIT_ANIMAL then
        hitAnimal(engine.strm_read(stream, 1))
    elseif message == MOUSE_PEEK then
        peek(engine.strm_read(stream, 1))
    elseif message == MOUSE_SHOOT then
        shoot(engine.strm_read(stream, 1))
    elseif message == MOUSE_HIDE then
        hide(engine.strm_read(stream, 1))
    end
    return 0
end

function HitSuccess(attacker, victim)
    return 0
end

function Start()
    return 0
end
