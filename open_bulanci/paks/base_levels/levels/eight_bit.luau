local engine = require("@engine")
local get, set = engine.get_global, engine.set_global

local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local PLAY_ON_SHOW, PERIODIC = 1, 6
local INCLUDE_INVISIBLE, REQUIRE_CONTAINMENT, INCLUDE_OPPONENTS = 2, 4, 8
local RIGHT, DOWN, BUCKSHOT = 1, 3, 2

local PILLOW_HITS, UPPER_CRATE_HITS, LOWER_CRATE_HITS, COVER_HITS = 3, 4, 5, 6
local INSIDE, BELOW, BESIDE, TRACK = 7, 8, 9, 10
local NETWORK_STREAM, SHOT_FRAMES, GUARD_HITS, ABOVE = 11, 12, 13, 14

local GUARD, COVER, BLOCKER, TARGET, FALL = 9, 16, 18, 19, 20
local PEEK_RIGHT, PEEK_DOWN, SHOOT_RIGHT, SHOOT_DOWN, DEAD = 0, 1, 4, 5, 10
local COVER_LIMIT, GUARD_LIMIT = 2, 8
local HOST, GUARD_MESSAGE, HIT_MESSAGE, TELEPORT_MESSAGE = 1, 1, 2, 3
local SHOT_SOUND, HURT_SOUND, FALL_SOUND, CRACK_SOUND, BREAK_SOUND = 0, 1, 2, 3, 4

local breakables = {
    [10] = {hits = PILLOW_HITS, limit = 9, hitsPerFrame = 3},
    [12] = {hits = UPPER_CRATE_HITS, limit = 4, hitsPerFrame = 2},
    [14] = {hits = LOWER_CRATE_HITS, limit = 4, hitsPerFrame = 2},
    [COVER] = {hits = COVER_HITS, limit = COVER_LIMIT},
}

function Describe(language)
    set(1, 5)
    set(2, "C7B4C92B-5196-4b24-A090-0BF090A95DB3")
    set(0, language == 1 and "V zajetí 8-bitu" or "8-bit")
    return 0
end

local function scenery(x, y, image, depth)
    engine.insert_view(engine.set_order_axis(engine.create_image(x, y, image), depth))
end

local function animation(slot, x, y, tracks, depth, hidden)
    local view = engine.create_anim(x, y, 0, tracks)
    engine.bind_to_slot(view, slot)
    engine.set_order_axis(view, depth)
    if hidden then
        engine.hide_view(view)
    end
    engine.insert_view(view)
end

local function block(left, top, right, bottom, slot, hidden)
    local view = engine.create_obstacle(left, top, right, bottom)
    if slot then
        engine.bind_to_slot(view, slot)
    end
    if hidden then
        engine.hide_view(view)
    end
    engine.insert_view(view)
end

local function defineZones()
    local portal = INCLUDE_INVISIBLE + REQUIRE_CONTAINMENT
    engine.define_trace_area(0, 30, 185, 105, 243, portal)
    engine.define_trace_area(1, 442, 67, 515, 131, portal)
    engine.define_trace_area(2, 694, 377, 770, 440, portal)
    engine.define_trace_area(3, 191, 73, 251, 123, INCLUDE_INVISIBLE + INCLUDE_OPPONENTS)
    engine.define_trace_area(4, 200, 128, 243, 322, INCLUDE_OPPONENTS)
    engine.define_trace_area(5, 257, 80, 785, 116, INCLUDE_OPPONENTS)
    engine.define_trace_area(6, 200, 9, 243, 50, INCLUDE_OPPONENTS)
end

function Initialize()
    set(PILLOW_HITS, 0)
    set(UPPER_CRATE_HITS, 0)
    set(LOWER_CRATE_HITS, 0)
    set(COVER_HITS, 0)
    set(INSIDE, 0)
    set(BELOW, 0)
    set(BESIDE, 0)
    set(ABOVE, 0)
    set(GUARD_HITS, 0)
    set(TRACK, 0)
    set(NETWORK_STREAM, 0)

    local frames = engine.new_collection()
    set(SHOT_FRAMES, frames)
    for _, resource in ipairs({65633, 65634, 65635, 65632}) do
        engine.collection_insert(frames, -1, engine.get_resource(resource))
    end
    if engine.is_net() ~= 0 then
        set(NETWORK_STREAM, engine.strm_create_mem(4096, 4096))
        engine.set_comm_strm(get(NETWORK_STREAM))
    end

    engine.load_preface(65641)
    engine.set_music(65864, 65536)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, 65636))
    engine.set_insert_mode(DEPTH)
    scenery(58, 250, 65631, -25)
    scenery(576, 80, 65637, -25)
    scenery(300, 106, 65629, -67)
    scenery(133, 55, 65630, -30)
    animation(GUARD, 199, 77, {65795, 65798, 65796, 65799, 65794, 65797}, -17)
    animation(FALL, 175, 22, {65800}, -17, true)
    animation(10, 54, 49, {65790}, -35)
    animation(12, 506, 256, {65792}, -17)
    animation(14, 507, 376, {65793}, -17)
    animation(COVER, 175, 55, {65791}, -25)

    engine.set_insert_mode(FOREGROUND)
    block(95, 320, 245, 402)
    block(577, 109, 702, 166)
    block(303, 150, 422, 257)
    block(126, 73, 174, 123)
    block(58, 73, 110, 123, 11)
    block(522, 262, 598, 305, 13)
    block(533, 390, 609, 429, 15)
    block(191, 73, 251, 123, 17)
    block(191, 73, 251, 123, BLOCKER, true)
    block(191, 73, 251, 123, TARGET, true)
    if engine.is_server() ~= 0 then
        defineZones()
    end
    engine.insert_bulanci()
    return 0
end

function Start()
    if engine.is_server() ~= 0 then
        engine.register_timer(0, 3000, PERIODIC)
    end
    return 0
end

function Shutdown()
    set(SHOT_FRAMES, engine.free_object(get(SHOT_FRAMES)))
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

local function fire(track)
    if track == SHOOT_RIGHT then
        engine.fire_shot_ex(260, 96, RIGHT, GUARD, BUCKSHOT, get(SHOT_FRAMES))
    else
        engine.fire_shot_ex(221, 136, DOWN, GUARD, BUCKSHOT, get(SHOT_FRAMES))
    end
    engine.play_slot_sound(SHOT_SOUND, GUARD)
end

local function guardMarker(marker)
    local track = get(TRACK)
    if track < 2 then
        engine.hide_view(engine.get_slot(BLOCKER))
    elseif marker == 0 then
        engine.show_view(engine.get_slot(TARGET))
        engine.hide_view(engine.get_slot(BLOCKER))
    elseif track > 3 and marker == 1 then
        fire(track)
    elseif marker == (track > 3 and 2 or 1) then
        engine.hide_view(engine.get_slot(TARGET))
        engine.show_view(engine.get_slot(BLOCKER))
    else
        engine.hide_view(engine.get_slot(BLOCKER))
    end
end

function ImageNotify(slot, marker)
    local prop = breakables[slot]
    if prop then
        engine.pause_anim(engine.get_slot(slot))
        if get(prop.hits) == prop.limit then
            engine.remove_view(engine.get_slot(slot + 1), 1)
            engine.set_order_axis(engine.get_slot(slot), -120)
        end
    elseif slot == GUARD then
        guardMarker(marker)
    elseif slot == FALL then
        engine.hide_view(engine.get_slot(BLOCKER))
        engine.set_order_axis(engine.get_slot(FALL), -120)
    end
    return 0
end

local function damageProp(slot, prop)
    local hits = get(prop.hits)
    if hits >= prop.limit then
        return false
    end
    local sound = hits + 1 == prop.limit and BREAK_SOUND or CRACK_SOUND
    if slot == COVER then
        engine.play_slot_sound(sound, slot)
        engine.seek_anim(engine.get_slot(slot), hits)
        engine.play_anim(engine.get_slot(slot), 0)
        set(prop.hits, hits + 1)
    else
        local frame = math.floor(hits / prop.hitsPerFrame)
        set(prop.hits, hits + 1)
        engine.play_slot_sound(sound, slot)
        if (hits + 1) % prop.hitsPerFrame == 0 then
            engine.seek_anim(engine.get_slot(slot), frame)
            engine.play_anim(engine.get_slot(slot), 0)
        end
    end
    return true
end

local function damageGuard()
    local hits = get(GUARD_HITS) + 1
    set(GUARD_HITS, hits)
    if hits < GUARD_LIMIT then
        engine.play_slot_sound(HURT_SOUND, GUARD)
        return
    end
    engine.play_slot_sound(FALL_SOUND, GUARD)
    engine.pause_anim(engine.get_slot(GUARD))
    engine.hide_view(engine.get_slot(GUARD))
    engine.hide_view(engine.get_slot(TARGET))
    engine.show_view(engine.get_slot(BLOCKER))
    engine.show_view(engine.get_slot(FALL))
    engine.play_anim(engine.get_slot(FALL), 0)
    set(TRACK, DEAD)
end

local function applyHit(victim)
    if victim == TARGET then
        damageGuard()
    else
        local slot = victim - 1
        local prop = breakables[slot]
        if not prop or not damageProp(slot, prop) then
            return
        end
    end
    broadcast(HIT_MESSAGE, victim)
end

function Hit(victim, attacker, direction)
    if engine.is_server() ~= 0 then
        applyHit(victim)
    end
    return 0
end

function HitSuccess(attacker, victim)
    return 0
end

local function startGuard(track)
    set(TRACK, track)
    engine.set_anim(engine.get_slot(GUARD), track, PLAY_ON_SHOW)
    engine.play_anim(engine.get_slot(GUARD), 0)
    engine.show_view(engine.get_slot(BLOCKER))
    broadcast(GUARD_MESSAGE, track)
end

local function guardBusy()
    return get(TRACK) == DEAD or engine.is_animation_playing(engine.get_slot(GUARD)) == 1
        or get(INSIDE) ~= 0
end

local function canExposeGuard()
    return get(ABOVE) <= 0 and (get(BELOW) == 0 or get(BESIDE) == 0)
end

local function reactToActor(peek, shoot)
    if engine.rand(0, 1) == 0 and not guardBusy() then
        local canShoot = get(COVER_HITS) >= COVER_LIMIT and canExposeGuard()
        startGuard(canShoot and shoot or peek)
    end
end

function Timer(index)
    if engine.rand(0, 2) ~= 0 or get(TRACK) == DEAD or get(COVER_HITS) < COVER_LIMIT then
        return 0
    end
    if guardBusy() then
        return 0
    end
    if not canExposeGuard() then
        startGuard(engine.rand(PEEK_RIGHT, PEEK_DOWN))
    elseif get(BESIDE) ~= 0 then
        startGuard(engine.rand(0, 3) == 0 and SHOOT_RIGHT or PEEK_RIGHT)
    elseif get(BELOW) ~= 0 then
        startGuard(engine.rand(0, 3) == 0 and SHOOT_DOWN or PEEK_DOWN)
    else
        startGuard(engine.rand(2, 3))
    end
    return 0
end

local function teleport(actor, destination, allowOccupied)
    if destination == 0 then
        return engine.teleport_player_to(actor, 40, 195, allowOccupied)
    elseif destination == 1 then
        return engine.teleport_player_to(actor, 452, 77, allowOccupied)
    end
    return engine.teleport_player_to(actor, 704, 387, allowOccupied)
end

local function usePortal(actor, first, second)
    if engine.rand(0, 10) >= 5 then
        first, second = second, first
    end
    if teleport(actor, first, 0) == 1 then
        broadcast(TELEPORT_MESSAGE + actor, first)
    elseif teleport(actor, second, 0) == 1 then
        broadcast(TELEPORT_MESSAGE + actor, second)
    end
end

local occupants = {[3] = INSIDE, [4] = BELOW, [5] = BESIDE, [6] = ABOVE}

function EnterZone(zoneId, actorSlot)
    if zoneId == 0 then
        usePortal(actorSlot, 1, 2)
    elseif zoneId == 1 then
        usePortal(actorSlot, 0, 2)
    elseif zoneId == 2 then
        usePortal(actorSlot, 0, 1)
    else
        local count = occupants[zoneId]
        if count then
            set(count, get(count) + 1)
            if count == BELOW then
                reactToActor(PEEK_DOWN, SHOOT_DOWN)
            elseif count == BESIDE then
                reactToActor(PEEK_RIGHT, SHOOT_RIGHT)
            end
        end
    end
    return 0
end

function LeaveZone(zoneId, actorSlot)
    local count = occupants[zoneId]
    if count then
        set(count, get(count) - 1)
    end
    return 0
end

function Receive(stream)
    local message = engine.strm_read(stream, 1)
    if message == GUARD_MESSAGE then
        startGuard(engine.strm_read(stream, 1))
    elseif message == HIT_MESSAGE then
        applyHit(engine.strm_read(stream, 1))
    elseif message >= TELEPORT_MESSAGE and message < TELEPORT_MESSAGE + 4 then
        teleport(message - TELEPORT_MESSAGE, engine.strm_read(stream, 1), 1)
    end
    return 0
end
