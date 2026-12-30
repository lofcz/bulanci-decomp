local engine = require("@engine")
local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local PLAY_ON_SHOW, REPEAT = 1, 2
local TRACK_TIME, PAUSED_PERIODIC = 2, 7
local NETWORK_STREAM = 3
local FURNACE, FURNACE_TIMER = 6, 0
local FIRST_PIPE, NO_SLOT, NEW_TIMER = 10, 255, -1
local FURNACE_SOUND, IMPACT_SOUND, SHOT_SOUND = 0, 1, 2
local START_FURNACE, FIRE_PIPE = 0, 1
local LEFT, RIGHT, UP, DOWN = 0, 1, 2, 3
local BUCKSHOT = 1

local entrances = {
    [10] = {direction = UP, outlet = 3},
    [11] = {direction = UP, outlet = 4},
    [12] = {direction = DOWN, outlet = 2},
    [13] = {direction = DOWN, outlet = 0},
    [14] = {direction = LEFT, outlet = 1},
}

local outlets = {
    [0] = {x = 150, y = 29, direction = DOWN},
    [1] = {x = 592, y = 32, direction = DOWN},
    [2] = {x = 461, y = 440, direction = UP},
    [3] = {x = 500, y = 440, direction = UP},
    [4] = {x = 38, y = 409, direction = RIGHT},
}

function Describe(language)
    engine.set_global(1, 3)
    engine.set_global(2, "C48AEB13-1BE6-41e1-A50E-7BBA39E43188")
    engine.set_global(0, language == 1 and "Noční směna" or "Steel works")
    return 0
end

local function block(left, top, right, bottom, slot)
    local obstacle = engine.create_obstacle(left, top, right, bottom)
    if slot then
        engine.bind_to_slot(obstacle, slot)
    end
    engine.insert_view(obstacle)
end

function Initialize()
    engine.set_global(NETWORK_STREAM, 0)
    if engine.is_net() ~= 0 then
        engine.set_global(NETWORK_STREAM, engine.strm_create_mem(1024, 1024))
        engine.set_comm_strm(engine.get_global(NETWORK_STREAM))
    end
    if engine.is_server() ~= 0 then
        engine.register_timer(FURNACE_TIMER, 0, PAUSED_PERIODIC)
    end

    engine.load_preface(65624)
    engine.set_music(65863, 65538)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, 65623))
    engine.insert_view(engine.create_anim(701, 180, PLAY_ON_SHOW + REPEAT, {65780}))
    engine.set_insert_mode(DEPTH)
    engine.insert_view(engine.set_order_axis(engine.create_image(129, 99, 65622), -110))
    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.create_image(0, 0, 65621))
    engine.insert_view(engine.create_image(736, 323, 65626))
    engine.insert_view(engine.create_image(551, 425, 65620))
    engine.insert_view(engine.create_image(713, 0, 65625))
    local furnace = engine.create_anim(538, -347, 0, {65781})
    engine.insert_view(engine.bind_to_slot(furnace, FURNACE))

    block(685, 148, 799, 245)
    block(695, 254, 799, 362)
    block(0, 0, 27, 23)
    block(0, 496, 447, 515)
    block(524, 507, 799, 515)
    block(641, 0, 743, 60)
    block(623, 475, 724, 515)

    block(136, 17, 168, 27, 10)
    block(579, 20, 610, 30, 11)
    block(447, 450, 477, 460, 12)
    block(494, 450, 524, 460, 13)
    block(26, 390, 36, 431, 14)
    block(136, 0, 168, 17)
    block(579, 0, 610, 20)
    block(447, 460, 524, 515)
    block(0, 390, 26, 431)

    block(232, 148, 410, 220)
    block(200, 190, 232, 220)
    block(127, 220, 367, 296)
    block(162, 296, 320, 342)
    block(220, 240, 300, 370)
    block(320, 296, 342, 315)
    block(367, 232, 390, 256)
    engine.insert_bulanci()
    return 0
end

function Shutdown()
    local stream = engine.get_global(NETWORK_STREAM)
    if stream ~= 0 then
        engine.set_global(NETWORK_STREAM, engine.strm_destroy(stream))
    end
    return 0
end

local function send(message, shot)
    if engine.is_net() ~= 0 then
        local stream = engine.get_global(NETWORK_STREAM)
        engine.strm_set_size(stream, 0)
        engine.strm_write(stream, message, 1)
        if shot then
            engine.strm_write(stream, shot, 2)
        end
        engine.strm_send(stream)
    end
end

function Start()
    if engine.is_server() ~= 0 then
        engine.set_timer_delay(FURNACE_TIMER, 30000 + engine.rand(0, 6) * 5000)
        engine.resume_timer(FURNACE_TIMER)
    end
    return 0
end

local function startFurnace()
    engine.play_anim(engine.get_slot(FURNACE), 0)
    engine.play_slot_sound(FURNACE_SOUND, NO_SLOT)
    if engine.is_server() ~= 0 then
        engine.suspend_timer(FURNACE_TIMER)
        send(START_FURNACE)
    end
end

function ImageNotify(slot, marker)
    if slot == FURNACE then
        if marker ~= 0 then
            return Start()
        end
        engine.pause_anim(engine.get_slot(FURNACE))
        if engine.is_server() ~= 0 then
            engine.set_timer_delay(FURNACE_TIMER, 10000)
        end
    end
    return 0
end

function Hit(victim, attacker, direction)
    local pipe = entrances[victim]
    if pipe and direction == pipe.direction then
        engine.play_slot_sound(IMPACT_SOUND, victim)
        if engine.is_server() ~= 0 then
            local timer = engine.register_timer(NEW_TIMER, 2000, TRACK_TIME)
            engine.set_timer_data(timer, pipe.outlet + bit32.lshift(attacker, 8))
        end
    end
    return 0
end

local function firePipe(shot)
    local outlet = outlets[bit32.band(shot, 255)] or outlets[0]
    local attacker = bit32.rshift(shot, 8)
    engine.fire_shot(outlet.x, outlet.y, outlet.direction, attacker, BUCKSHOT)
    engine.play_slot_sound(SHOT_SOUND, FIRST_PIPE + attacker)
    if engine.is_server() ~= 0 then
        send(FIRE_PIPE, shot)
    end
end

function Timer(index)
    if engine.is_server() ~= 0 then
        if index == FURNACE_TIMER then
            startFurnace()
        else
            firePipe(engine.get_timer_data(index))
        end
    end
    return 0
end

function Receive(stream)
    local channel = engine.get_global(NETWORK_STREAM)
    local message = engine.strm_read(channel, 1)
    if message == START_FURNACE then
        startFurnace()
    elseif message == FIRE_PIPE then
        firePipe(engine.strm_read(channel, 2))
    end
    return 0
end

local function ignore()
    return 0
end

HitSuccess = ignore
EnterZone = ignore
LeaveZone = ignore
