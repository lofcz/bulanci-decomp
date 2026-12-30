local engine = require("@engine")
local get, set = engine.get_global, engine.set_global

local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local PLAY_ON_SHOW, PERIODIC = 1, 6
local INCLUDE_INVISIBLE, REQUIRE_CONTAINMENT, INCLUDE_OPPONENTS = 2, 4, 8
local LEFT, RIGHT, UP, DOWN = 0, 1, 2, 3
local BUCKSHOT, APPEND = 2, -1

local LEFT_WALL_HITS, UPPER_CRATE_HITS, LOWER_CRATE_HITS, COVER_HITS = 3, 4, 5, 6
local INSIDE, BELOW, BESIDE, GUARD_TRACK = 7, 8, 9, 10
local NETWORK_STREAM, SHOT_FRAMES, GUARD_HITS, ABOVE = 11, 12, 13, 14

local GUARD, LEFT_WALL, UPPER_CRATE, LOWER_CRATE = 9, 10, 12, 14
local COVER, BLOCKER, TARGET, FALL = 16, 18, 19, 20
local PEEK_RIGHT, PEEK_DOWN, LOOK_RIGHT, LOOK_DOWN = 0, 1, 2, 3
local SHOOT_RIGHT, SHOOT_DOWN, DEAD = 4, 5, 10
local EXPOSE_MARKER, FIRE_MARKER = 0, 1
local RETRACT_AFTER_LOOK, RETRACT_AFTER_SHOT = 1, 2
local GUARD_TIMER, GUARD_POLL_MS = 0, 3000
local GROUND_DEPTH = -120
local COVER_LIMIT, GUARD_LIMIT = 2, 8
local HOST, GUARD_MESSAGE, HIT_MESSAGE, TELEPORT_MESSAGE = 1, 1, 2, 3
local SHOT_SOUND, HURT_SOUND, FALL_SOUND, CRACK_SOUND, BREAK_SOUND = 0, 1, 2, 3, 4

local TITLE_CARD, MUSIC, SOUNDS = 65641, 65864, 65536
local PORTAL_FLOOR, BOX, DOME, PYRAMID, UPRIGHT = 65636, 65631, 65637, 65629, 65630
local shotSprites = {[LEFT] = 65633, [RIGHT] = 65634, [UP] = 65635, [DOWN] = 65632}
local guardTracks = {65795, 65798, 65796, 65799, 65794, 65797}
local GUARD_FALL = 65800

local LEFT_PORTAL, TOP_PORTAL, RIGHT_PORTAL = 0, 1, 2
local portals = {
    {left = 30, top = 185, right = 105, bottom = 243, exits = {TOP_PORTAL, RIGHT_PORTAL}},
    {left = 442, top = 67, right = 515, bottom = 131, exits = {LEFT_PORTAL, RIGHT_PORTAL}},
    {left = 694, top = 377, right = 770, bottom = 440, exits = {LEFT_PORTAL, TOP_PORTAL}},
}
local LANDING_INSET = 10
local REQUIRE_FREE_EXIT, ALLOW_OCCUPIED_EXIT = 0, 1
local PLAYER_SLOTS = 4

local shelter = {
    left = 191, top = 73, right = 251, bottom = 123,
    count = INSIDE, flags = INCLUDE_INVISIBLE + INCLUDE_OPPONENTS,
}
local downLane = {
    left = 200, top = 128, right = 243, bottom = 322,
    count = BELOW, flags = INCLUDE_OPPONENTS, peek = PEEK_DOWN, shoot = SHOOT_DOWN,
    direction = DOWN, muzzleX = 221, muzzleY = 136,
}
local rightLane = {
    left = 257, top = 80, right = 785, bottom = 116,
    count = BESIDE, flags = INCLUDE_OPPONENTS, peek = PEEK_RIGHT, shoot = SHOOT_RIGHT,
    direction = RIGHT, muzzleX = 260, muzzleY = 96,
}
local guardZones = {
    shelter,
    downLane,
    rightLane,
    {
        left = 200, top = 9, right = 243, bottom = 50,
        count = ABOVE, flags = INCLUDE_OPPONENTS,
    },
}
local FIRST_GUARD_ZONE = #portals

local breakables = {
    {
        slot = LEFT_WALL, track = 65790, x = 54, y = 49, depth = -35,
        hits = LEFT_WALL_HITS, limit = 9, hitsPerFrame = 3,
        bounds = {left = 58, top = 73, right = 110, bottom = 123},
    },
    {
        slot = UPPER_CRATE, track = 65792, x = 506, y = 256, depth = -17,
        hits = UPPER_CRATE_HITS, limit = 4, hitsPerFrame = 2,
        bounds = {left = 522, top = 262, right = 598, bottom = 305},
    },
    {
        slot = LOWER_CRATE, track = 65793, x = 507, y = 376, depth = -17,
        hits = LOWER_CRATE_HITS, limit = 4, hitsPerFrame = 2,
        bounds = {left = 533, top = 390, right = 609, bottom = 429},
    },
    {
        slot = COVER, track = 65791, x = 175, y = 55, depth = -25,
        hits = COVER_HITS, limit = COVER_LIMIT, bounds = shelter,
    },
}
local propsBySlot, propsByTarget = {}, {}
for _, prop in ipairs(breakables) do
    prop.target = prop.slot + 1
    propsBySlot[prop.slot] = prop
    propsByTarget[prop.target] = prop
end

local TITLE, VERSION, GUID = 0, 1, 2
local CZECH = 1

function Describe(language)
    set(VERSION, 5)
    set(GUID, "C7B4C92B-5196-4b24-A090-0BF090A95DB3")
    set(TITLE, language == CZECH and "V zajetí 8-bitu" or "8-bit")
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

local function blockArea(area, slot, hidden)
    block(area.left, area.top, area.right, area.bottom, slot, hidden)
end

local function defineZones()
    local flags = INCLUDE_INVISIBLE + REQUIRE_CONTAINMENT
    for index, zone in ipairs(portals) do
        engine.define_trace_area(index - 1, zone.left, zone.top, zone.right, zone.bottom, flags)
    end
    for index, zone in ipairs(guardZones) do
        local id = FIRST_GUARD_ZONE + index - 1
        engine.define_trace_area(id, zone.left, zone.top, zone.right, zone.bottom, zone.flags)
    end
end

function Initialize()
    for _, prop in ipairs(breakables) do
        set(prop.hits, 0)
    end
    for _, zone in ipairs(guardZones) do
        set(zone.count, 0)
    end
    set(GUARD_HITS, 0)
    set(GUARD_TRACK, PEEK_RIGHT)
    set(NETWORK_STREAM, 0)

    local frames = engine.new_collection()
    set(SHOT_FRAMES, frames)
    for direction = LEFT, DOWN do
        engine.collection_insert(frames, APPEND, engine.get_resource(shotSprites[direction]))
    end
    if engine.is_net() ~= 0 then
        set(NETWORK_STREAM, engine.strm_create_mem(4096, 4096))
        engine.set_comm_strm(get(NETWORK_STREAM))
    end

    engine.load_preface(TITLE_CARD)
    engine.set_music(MUSIC, SOUNDS)
    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, PORTAL_FLOOR))
    engine.set_insert_mode(DEPTH)
    scenery(58, 250, BOX, -25)
    scenery(576, 80, DOME, -25)
    scenery(300, 106, PYRAMID, -67)
    scenery(133, 55, UPRIGHT, -30)
    animation(GUARD, 199, 77, guardTracks, -17)
    animation(FALL, 175, 22, {GUARD_FALL}, -17, true)
    for _, prop in ipairs(breakables) do
        animation(prop.slot, prop.x, prop.y, {prop.track}, prop.depth)
    end

    engine.set_insert_mode(FOREGROUND)
    block(95, 320, 245, 402)
    block(577, 109, 702, 166)
    block(303, 150, 422, 257)
    block(126, 73, 174, 123)
    for _, prop in ipairs(breakables) do
        blockArea(prop.bounds, prop.target)
    end
    blockArea(shelter, BLOCKER, true)
    blockArea(shelter, TARGET, true)
    if engine.is_server() ~= 0 then
        defineZones()
    end
    engine.insert_bulanci()
    return 0
end

function Start()
    if engine.is_server() ~= 0 then
        engine.register_timer(GUARD_TIMER, GUARD_POLL_MS, PERIODIC)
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

local function fireAlong(lane)
    engine.fire_shot_ex(lane.muzzleX, lane.muzzleY, lane.direction, GUARD, BUCKSHOT, get(SHOT_FRAMES))
    engine.play_slot_sound(SHOT_SOUND, GUARD)
end

local function guardMarker(marker)
    local track = get(GUARD_TRACK)
    local shooting = track >= SHOOT_RIGHT
    if track < LOOK_RIGHT then
        engine.hide_view(engine.get_slot(BLOCKER))
    elseif marker == EXPOSE_MARKER then
        engine.show_view(engine.get_slot(TARGET))
        engine.hide_view(engine.get_slot(BLOCKER))
    elseif shooting and marker == FIRE_MARKER then
        fireAlong(track == SHOOT_RIGHT and rightLane or downLane)
    elseif marker == (shooting and RETRACT_AFTER_SHOT or RETRACT_AFTER_LOOK) then
        engine.hide_view(engine.get_slot(TARGET))
        engine.show_view(engine.get_slot(BLOCKER))
    else
        engine.hide_view(engine.get_slot(BLOCKER))
    end
end

function ImageNotify(slot, marker)
    local prop = propsBySlot[slot]
    if prop then
        engine.pause_anim(engine.get_slot(slot))
        if get(prop.hits) == prop.limit then
            engine.remove_view(engine.get_slot(prop.target), 1)
            engine.set_order_axis(engine.get_slot(slot), GROUND_DEPTH)
        end
    elseif slot == GUARD then
        guardMarker(marker)
    elseif slot == FALL then
        engine.hide_view(engine.get_slot(BLOCKER))
        engine.set_order_axis(engine.get_slot(FALL), GROUND_DEPTH)
    end
    return 0
end

local function damageProp(prop)
    local slot = prop.slot
    local hits = get(prop.hits)
    if hits >= prop.limit then
        return false
    end
    local nextHits = hits + 1
    local sound = nextHits == prop.limit and BREAK_SOUND or CRACK_SOUND
    if slot == COVER then
        engine.play_slot_sound(sound, slot)
        engine.seek_anim(engine.get_slot(slot), hits)
        engine.play_anim(engine.get_slot(slot), 0)
        set(prop.hits, nextHits)
    else
        local frame = math.floor(hits / prop.hitsPerFrame)
        set(prop.hits, nextHits)
        engine.play_slot_sound(sound, slot)
        if nextHits % prop.hitsPerFrame == 0 then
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
    set(GUARD_TRACK, DEAD)
end

local function applyHit(victim)
    if victim == TARGET then
        damageGuard()
    else
        local prop = propsByTarget[victim]
        if not prop or not damageProp(prop) then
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
    set(GUARD_TRACK, track)
    engine.set_anim(engine.get_slot(GUARD), track, PLAY_ON_SHOW)
    engine.play_anim(engine.get_slot(GUARD), 0)
    engine.show_view(engine.get_slot(BLOCKER))
    broadcast(GUARD_MESSAGE, track)
end

local function guardBusy()
    return get(GUARD_TRACK) == DEAD or engine.is_animation_playing(engine.get_slot(GUARD)) == 1
        or get(INSIDE) ~= 0
end

local function canExposeGuard()
    return get(ABOVE) <= 0 and (get(BELOW) == 0 or get(BESIDE) == 0)
end

local function reactToActor(lane)
    if engine.rand(0, 1) == 0 and not guardBusy() then
        local canShoot = get(COVER_HITS) >= COVER_LIMIT and canExposeGuard()
        startGuard(canShoot and lane.shoot or lane.peek)
    end
end

local function watchLane(lane)
    startGuard(engine.rand(0, 3) == 0 and lane.shoot or lane.peek)
end

function Timer(index)
    if engine.rand(0, 2) ~= 0 or get(GUARD_TRACK) == DEAD or get(COVER_HITS) < COVER_LIMIT then
        return 0
    end
    if guardBusy() then
        return 0
    end
    if not canExposeGuard() then
        startGuard(engine.rand(PEEK_RIGHT, PEEK_DOWN))
    elseif get(rightLane.count) ~= 0 then
        watchLane(rightLane)
    elseif get(downLane.count) ~= 0 then
        watchLane(downLane)
    else
        startGuard(engine.rand(LOOK_RIGHT, LOOK_DOWN))
    end
    return 0
end

local function teleport(actor, destination, allowOccupied)
    local portal = portals[destination + 1] or portals[#portals]
    local x, y = portal.left + LANDING_INSET, portal.top + LANDING_INSET
    return engine.teleport_player_to(actor, x, y, allowOccupied)
end

local function usePortal(actor, first, second)
    if engine.rand(0, 10) >= 5 then
        first, second = second, first
    end
    if teleport(actor, first, REQUIRE_FREE_EXIT) == 1 then
        broadcast(TELEPORT_MESSAGE + actor, first)
    elseif teleport(actor, second, REQUIRE_FREE_EXIT) == 1 then
        broadcast(TELEPORT_MESSAGE + actor, second)
    end
end

local function guardZone(zoneId)
    return guardZones[zoneId - FIRST_GUARD_ZONE + 1]
end

function EnterZone(zoneId, actorSlot)
    local portal = portals[zoneId + 1]
    if portal then
        usePortal(actorSlot, portal.exits[1], portal.exits[2])
        return 0
    end
    local zone = guardZone(zoneId)
    if zone then
        set(zone.count, get(zone.count) + 1)
        if zone.peek ~= nil then
            reactToActor(zone)
        end
    end
    return 0
end

function LeaveZone(zoneId, actorSlot)
    local zone = guardZone(zoneId)
    if zone then
        set(zone.count, get(zone.count) - 1)
    end
    return 0
end

function Receive(stream)
    local message = engine.strm_read(stream, 1)
    if message == GUARD_MESSAGE then
        startGuard(engine.strm_read(stream, 1))
    elseif message == HIT_MESSAGE then
        applyHit(engine.strm_read(stream, 1))
    elseif message >= TELEPORT_MESSAGE and message < TELEPORT_MESSAGE + PLAYER_SLOTS then
        teleport(message - TELEPORT_MESSAGE, engine.strm_read(stream, 1), ALLOW_OCCUPIED_EXIT)
    end
    return 0
end
