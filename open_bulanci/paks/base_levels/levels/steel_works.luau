local engine = require("@engine")
local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local PLAY_ON_SHOW, REPEAT = 1, 2
local TRACK_TIME, PAUSED_PERIODIC = 2, 7
local NETWORK_STREAM = 3
local CRANE, CRANE_TIMER = 6, 0
local FIRST_PIPE, NO_SLOT, NEW_TIMER = 10, 255, -1
local CRANE_SOUND, IMPACT_SOUND, SHOT_SOUND = 0, 1, 2
local MOVE_CRANE, FIRE_PIPE = 0, 1
local LEFT, RIGHT, UP, DOWN = 0, 1, 2, 3
local BULLET = 1
local TITLE_CARD, MUSIC, SOUNDS = 65624, 65863, 65538
local FOUNDRY_FLOOR, MOLTEN_STEEL, STEEL_DRUM = 65623, 65780, 65622
local TRUSS, SUPPORT, CRATES, LAMP = 65621, 65626, 65620, 65625
local CRANE_TRACK, UNLOAD_MARKER = 65781, 0
local CRANE_IDLE_MS, CRANE_STEP_MS = 30000, 5000
local UNLOAD_MS, PIPE_TRAVEL_MS = 10000, 2000
local OUTLET_MASK, ATTACKER_SHIFT, PIPE_SHOT_BYTES = 0xff, 8, 2
local FLOOR_BOTTOM = 515

local TOP_LEFT, TOP_RIGHT, BOTTOM_LEFT, BOTTOM_RIGHT, LEFT_WALL = 0, 1, 2, 3, 4
local opposite = {[LEFT] = RIGHT, [RIGHT] = LEFT, [UP] = DOWN, [DOWN] = UP}
local pipes = {
    [TOP_LEFT] = {
        left = 136, top = 17, right = 168, bottom = 27,
        exitX = 150, exitY = 29, faces = DOWN, outlet = BOTTOM_RIGHT,
    },
    [TOP_RIGHT] = {
        left = 579, top = 20, right = 610, bottom = 30,
        exitX = 592, exitY = 32, faces = DOWN, outlet = LEFT_WALL,
    },
    [BOTTOM_LEFT] = {
        left = 447, top = 450, right = 477, bottom = 460,
        exitX = 461, exitY = 440, faces = UP, outlet = BOTTOM_LEFT,
    },
    [BOTTOM_RIGHT] = {
        left = 494, top = 450, right = 524, bottom = 460,
        exitX = 500, exitY = 440, faces = UP, outlet = TOP_LEFT,
    },
    [LEFT_WALL] = {
        left = 26, top = 390, right = 36, bottom = 431,
        exitX = 38, exitY = 409, faces = RIGHT, outlet = TOP_RIGHT,
    },
}

local TITLE, VERSION, GUID = 0, 1, 2
local CZECH = 1

function Describe(language)
    engine.set_global(VERSION, 3)
    engine.set_global(GUID, "C48AEB13-1BE6-41e1-A50E-7BBA39E43188")
    engine.set_global(TITLE, language == CZECH and "Noční směna" or "Steel works")
    return 0
end

local function block(left, top, right, bottom, slot)
    local obstacle = engine.create_obstacle(left, top, right, bottom)
    if slot then
        engine.bind_to_slot(obstacle, slot)
    end
    engine.insert_view(obstacle)
end

local function installPipes()
    for id = TOP_LEFT, LEFT_WALL do
        local mouth = pipes[id]
        block(mouth.left, mouth.top, mouth.right, mouth.bottom, FIRST_PIPE + id)
    end
    for id = TOP_LEFT, TOP_RIGHT do
        local mouth = pipes[id]
        block(mouth.left, 0, mouth.right, mouth.top)
    end
    block(pipes[BOTTOM_LEFT].left, pipes[BOTTOM_LEFT].bottom, pipes[BOTTOM_RIGHT].right, FLOOR_BOTTOM)
    local side = pipes[LEFT_WALL]
    block(0, side.top, side.left, side.bottom)
end

function Initialize()
    engine.set_global(NETWORK_STREAM, 0)
    if engine.is_net() ~= 0 then
        engine.set_global(NETWORK_STREAM, engine.strm_create_mem(1024, 1024))
        engine.set_comm_strm(engine.get_global(NETWORK_STREAM))
    end
    if engine.is_server() ~= 0 then
        engine.register_timer(CRANE_TIMER, 0, PAUSED_PERIODIC)
    end

    engine.load_preface(TITLE_CARD)
    engine.set_music(MUSIC, SOUNDS)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, FOUNDRY_FLOOR))
    engine.insert_view(engine.create_anim(701, 180, PLAY_ON_SHOW + REPEAT, {MOLTEN_STEEL}))
    engine.set_insert_mode(DEPTH)
    engine.insert_view(engine.set_order_axis(engine.create_image(129, 99, STEEL_DRUM), -110))
    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.create_image(0, 0, TRUSS))
    engine.insert_view(engine.create_image(736, 323, SUPPORT))
    engine.insert_view(engine.create_image(551, 425, CRATES))
    engine.insert_view(engine.create_image(713, 0, LAMP))
    local crane = engine.create_anim(538, -347, 0, {CRANE_TRACK})
    engine.insert_view(engine.bind_to_slot(crane, CRANE))

    block(685, 148, 799, 245)
    block(695, 254, 799, 362)
    block(0, 0, 27, 23)
    block(0, 496, pipes[BOTTOM_LEFT].left, FLOOR_BOTTOM)
    block(pipes[BOTTOM_RIGHT].right, 507, 799, FLOOR_BOTTOM)
    block(641, 0, 743, 60)
    block(623, 475, 724, FLOOR_BOTTOM)

    installPipes()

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

local function send(message, packedShot)
    if engine.is_net() ~= 0 then
        local stream = engine.get_global(NETWORK_STREAM)
        engine.strm_set_size(stream, 0)
        engine.strm_write(stream, message, 1)
        if packedShot ~= nil then
            engine.strm_write(stream, packedShot, PIPE_SHOT_BYTES)
        end
        engine.strm_send(stream)
    end
end

local function scheduleDelivery()
    if engine.is_server() ~= 0 then
        engine.set_timer_delay(CRANE_TIMER, CRANE_IDLE_MS + engine.rand(0, 6) * CRANE_STEP_MS)
        engine.resume_timer(CRANE_TIMER)
    end
end

function Start()
    scheduleDelivery()
    return 0
end

local function moveCrane()
    engine.play_anim(engine.get_slot(CRANE), 0)
    engine.play_slot_sound(CRANE_SOUND, NO_SLOT)
    if engine.is_server() ~= 0 then
        engine.suspend_timer(CRANE_TIMER)
        send(MOVE_CRANE)
    end
end

function ImageNotify(slot, marker)
    if slot == CRANE then
        if marker == UNLOAD_MARKER then
            engine.pause_anim(engine.get_slot(CRANE))
            if engine.is_server() ~= 0 then
                engine.set_timer_delay(CRANE_TIMER, UNLOAD_MS)
            end
        else
            scheduleDelivery()
        end
    end
    return 0
end

function Hit(victim, attacker, direction)
    local pipe = pipes[victim - FIRST_PIPE]
    if pipe and direction == opposite[pipe.faces] then
        engine.play_slot_sound(IMPACT_SOUND, victim)
        if engine.is_server() ~= 0 then
            local timer = engine.register_timer(NEW_TIMER, PIPE_TRAVEL_MS, TRACK_TIME)
            local packedShot = pipe.outlet + bit32.lshift(attacker, ATTACKER_SHIFT)
            engine.set_timer_data(timer, packedShot)
        end
    end
    return 0
end

local function firePipe(packedShot)
    local outlet = pipes[bit32.band(packedShot, OUTLET_MASK)] or pipes[TOP_LEFT]
    local attacker = bit32.rshift(packedShot, ATTACKER_SHIFT)
    engine.fire_shot(outlet.exitX, outlet.exitY, outlet.faces, attacker, BULLET)
    engine.play_slot_sound(SHOT_SOUND, FIRST_PIPE + attacker)
    if engine.is_server() ~= 0 then
        send(FIRE_PIPE, packedShot)
    end
end

function Timer(index)
    if engine.is_server() ~= 0 then
        if index == CRANE_TIMER then
            moveCrane()
        else
            firePipe(engine.get_timer_data(index))
        end
    end
    return 0
end

function Receive(stream)
    local channel = engine.get_global(NETWORK_STREAM)
    local message = engine.strm_read(channel, 1)
    if message == MOVE_CRANE then
        moveCrane()
    elseif message == FIRE_PIPE then
        firePipe(engine.strm_read(channel, PIPE_SHOT_BYTES))
    end
    return 0
end

local function ignore()
    return 0
end

HitSuccess = ignore
EnterZone = ignore
LeaveZone = ignore
