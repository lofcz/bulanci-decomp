local engine = {}
local globals, slots, inserted, animations, timers, incoming, outgoing, packets, trace
local seed, network, nextId, nextTimer, active, attempts, zones, blocked

local function record(name, ...)
    local args = {...}
    for i, value in ipairs(args) do
        if type(value) == "table" then
            args[i] = "{" .. table.concat(value, ",") .. "}"
        end
    end
    table.insert(trace, name .. "(" .. table.concat(args, ",") .. ")")
end

local function handle()
    nextId = nextId + 1
    return nextId
end

function engine.set_global(index, value)
    record("set_global", index, value)
    globals[index] = value
    return value
end

function engine.get_global(index)
    return globals[index] or 0
end

function engine.evaluate_and_return_first(value)
    return value
end

local function signed(value)
    return (value + 2147483648) % 4294967296 - 2147483648
end

function engine.rand(low, high)
    seed = (seed * 214013 + 2531011) % 4294967296
    local product = signed(bit32.extract(seed, 16, 15) * (high - low + 1))
    local value = signed(low + math.modf(product / 32768))
    record("rand", low, high, value)
    return value
end

function engine.is_net()
    return network
end

function engine.is_server()
    return network == 2 and 0 or 1
end

local function unbind(view)
    for key, bound in pairs(slots) do
        if view == bound then
            slots[key] = nil
        end
    end
end

function engine.bind_to_slot(view, slot)
    record("bind_to_slot", view, slot)
    unbind(view)
    slot = slot % 256
    if slot < 128 then
        slots[slot] = view
    end
    return view
end

function engine.get_slot(slot)
    return slots[slot % 256] or 0
end

function engine.set_insert_mode(layer)
    record("set_insert_mode", layer)
    return layer % 256
end

function engine.insert_view(view)
    record("insert_view", view)
    inserted[view] = true
    return view
end

function engine.remove_view(view, release)
    record("remove_view", view, release)
    if inserted[view] or release ~= 0 then
        inserted[view] = nil
        unbind(view)
    end
    if release ~= 0 then
        animations[view] = nil
        return 0
    end
    return view
end

function engine.register_timer(index, delay, flags)
    record("register_timer", index, delay, flags)
    if index == -1 then
        index = nextTimer
    end
    nextTimer = math.max(nextTimer, index + 1)
    return index
end

function engine.set_timer_data(index, data)
    record("set_timer_data", index, data)
    timers[index] = data
    return index
end

function engine.get_timer_data(index)
    return timers[index] or 0
end

function engine.strm_set_size(stream, size)
    record("strm_set_size", stream, size)
    outgoing[stream] = table.create(size, 0)
    return stream
end

function engine.strm_write(stream, value, bytes)
    record("strm_write", stream, value, bytes)
    local data = outgoing[stream] or {}
    outgoing[stream] = data
    for offset = 0, bytes - 1 do
        table.insert(data, bit32.extract(value, offset * 8, 8))
    end
    return stream
end

function engine.strm_send(stream)
    record("strm_send", stream)
    table.insert(packets, table.clone(outgoing[stream] or {}))
    return stream
end

function engine.strm_read(stream, bytes)
    record("strm_read", stream, bytes)
    local value = 0
    for offset = 0, bytes - 1 do
        local byte = assert(table.remove(incoming, 1), "short level message")
        value += bit32.lshift(byte, offset * 8)
    end
    return if value >= 2147483648 then value - 4294967296 else value
end

function engine.create_anim(...)
    record("create_anim", ...)
    local view = handle()
    animations[view] = true
    return view
end

function engine.is_animation_playing(view)
    return animations[view] and active and 1 or 0
end

function engine.seek_anim(view, frame)
    record("seek_anim", view, frame)
    return animations[view] and view or 0
end

function engine.free_object(value)
    record("free_object", value)
    animations[value] = nil
    return 0
end

function engine.define_trace_area(zone, ...)
    record("define_trace_area", zone, ...)
    table.insert(zones, zone)
    return 0
end

function engine.teleport_player_to(actor, x, y, allowOccupied)
    record("teleport_player_to", actor, x, y, allowOccupied)
    attempts = attempts + 1
    return (allowOccupied ~= 0 or (not blocked and attempts % 3 == 0)) and 1 or 0
end

local function bind(names, result)
    for name in string.gmatch(names, "%S+") do
        engine[name] = function(...)
            record(name, ...)
            return result(...)
        end
    end
end

bind("create_image create_obstacle strm_create_mem new_collection get_resource create_mine", handle)
bind("load_preface set_music insert_bulanci insert_vampires insert_opponent " ..
     "define_simple_trace_area strm_destroy play_slot_sound fire_shot fire_shot_ex",
     function() return 0 end)
bind("set_order_axis set_obstacle_bounds enable_fire_through " ..
     "hide_view show_view set_position set_anim pause_anim play_anim set_anim_stop_frame " ..
     "set_timer_delay suspend_timer resume_timer set_comm_strm collection_insert",
     function(value) return value end)

local function invoke(name, callback, ...)
    record(name, ...)
    record("result", callback(...))
end

local function start(initialSeed, role)
    globals, slots, inserted, animations, timers, incoming, outgoing = {}, {}, {}, {}, {}, {}, {}
    zones, blocked = {}, false
    seed, network, nextId, nextTimer, active, attempts = initialSeed, role, 0, 0, false, 0
    invoke("Describe", Describe, 1)
    assert(type(globals[0]) == "string" and type(globals[1]) == "number" and type(globals[2]) == "string")
    invoke("Describe", Describe, 2)
    invoke("Initialize", Initialize)
    invoke("Start", Start)
end

local function run(initialSeed, role, full)
    packets, trace = {}, {}
    start(initialSeed, role)
    if full then
        for side = 0, 1 do
            invoke("EnterZone", EnterZone, side, side)
            for pass = 1, 4 do
                invoke("Timer", Timer, 0)
                for marker = 0, 2 do
                    invoke("ImageNotify", ImageNotify, 9, marker)
                end
            end
            invoke("LeaveZone", LeaveZone, side, side)
        end
        for direction = 0, 3 do
            for slot = 4, 14 do
                invoke("ImageNotify", ImageNotify, slot, direction)
            end
            for slot = 10, 14 do
                invoke("Hit", Hit, slot, direction, direction)
            end
        end
        for index = 1, nextTimer - 1 do
            invoke("Timer", Timer, index)
        end
        for _, target in ipairs({11, 13, 15, 17}) do
            for i = 1, 10 do
                invoke("Hit", Hit, target, 2, 0)
                invoke("ImageNotify", ImageNotify, target - 1, 0)
            end
        end
        for pass = 1, 4 do
            active = pass == 2
            for zone = 0, 6 do
                invoke("EnterZone", EnterZone, zone, pass - 1)
                invoke("Timer", Timer, 0)
                for marker = 0, 2 do
                    invoke("ImageNotify", ImageNotify, 9, marker)
                end
            end
            for zone = 6, 0, -1 do
                invoke("LeaveZone", LeaveZone, zone, pass - 1)
                invoke("Timer", Timer, 0)
            end
        end
        for _, target in ipairs({5, 7, 10, 19, 19, 19, 19, 19, 19, 19, 19}) do
            invoke("Hit", Hit, target, 0, 0)
        end
        invoke("ImageNotify", ImageNotify, 20, 0)
    else
        invoke("ImageNotify", ImageNotify, 0, 0)
        invoke("Hit", Hit, 0, 1, 2)
        invoke("Timer", Timer, 0)
        if #zones == 0 then
            table.insert(zones, 0)
        end
        table.insert(zones, -1)
        for _, zone in ipairs(zones) do
            for actor = 0, 3 do
                blocked = actor == 3
                invoke("EnterZone", EnterZone, zone, actor)
                invoke("LeaveZone", LeaveZone, zone, actor)
            end
        end
        blocked = false
    end
    local sent = packets
    packets = {}
    for message = 0, full and 6 or 0 do
        incoming = {message, message % 2, 0, 0}
        invoke("Receive", Receive, 1)
    end
    invoke("HitSuccess", HitSuccess, 1, 0)
    invoke("Shutdown", Shutdown)
    if role == 1 and #sent > 0 then
        start(initialSeed, 2)
        for _, packet in ipairs(sent) do
            incoming = packet
            invoke("Receive", Receive, 1)
            assert(#incoming == 0, "unread level message bytes")
        end
        invoke("Shutdown", Shutdown)
    end
    return table.concat(trace, "\n")
end

return engine, run
