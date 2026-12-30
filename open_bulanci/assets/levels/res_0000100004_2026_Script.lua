local engine = require("@engine")

local fn_0x0000

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "9B98D1B9-3B41-4772-9FEB-943FBEC4FD66")
    engine.set_global(0, "No jo no")
    return 0
end

function Initialize()
    engine.set_global(3, 0)
    if engine.is_net() ~= 0 then
        engine.set_global(3, engine.strm_create_mem(4096, 4096))
        engine.set_comm_strm(engine.get_global(3))
    end
    engine.load_preface(100001)
    engine.set_music(100003, 0)
    engine.set_insert_mode(0)
    engine.insert_view(engine.create_image(0, 0, 100002))
    engine.insert_view(engine.create_obstacle(461, 409, 480, 499))
    engine.insert_view(engine.create_obstacle(461, 391, 675, 409))
    engine.insert_view(engine.create_obstacle(696, 337, 784, 355))
    engine.insert_view(engine.create_obstacle(677, 337, 696, 410))
    engine.insert_view(engine.create_obstacle(353, 248, 372, 428))
    engine.insert_view(engine.create_obstacle(695, 121, 785, 140))
    engine.insert_view(engine.create_obstacle(245, 229, 785, 248))
    engine.insert_view(engine.create_obstacle(785, 14, 800, 499))
    engine.insert_view(engine.create_obstacle(245, 319, 264, 499))
    engine.insert_view(engine.create_obstacle(137, 140, 156, 410))
    engine.insert_view(engine.create_obstacle(137, 121, 588, 140))
    engine.insert_view(engine.create_obstacle(12, 0, 800, 14))
    engine.insert_view(engine.create_obstacle(12, 499, 800, 515))
    engine.insert_view(engine.create_obstacle(0, 0, 12, 515))
    engine.set_insert_mode(2)
    engine.set_insert_mode(1)
    engine.set_insert_mode(0)
    if engine.is_server() ~= 0 then
        engine.define_trace_area(0, 484, 419, 564, 489, 14)
        engine.define_trace_area(1, 701, 257, 781, 327, 14)
        engine.define_trace_area(2, 701, 149, 781, 219, 14)
        engine.define_trace_area(3, 17, 23, 97, 93, 14)
    end
    engine.insert_bulanci()
    return 0
end

function Shutdown()
    if engine.get_global(3) ~= 0 then
        engine.set_global(3, engine.strm_destroy(engine.get_global(3)))
    end
    return 0
end

function ImageNotify(slot, marker)
    return 0
end

function Hit(victim, attacker, direction)
    return 0
end

function HitSuccess(attacker, victim)
    return 0
end

function Timer(index)
    return 0
end

function EnterZone(zoneId, actorSlot)
    if zoneId == 1 then
        fn_0x0000(actorSlot, 498, 435)
    elseif zoneId == 2 then
        fn_0x0000(actorSlot, 715, 273)
    elseif zoneId == 3 then
        fn_0x0000(actorSlot, 715, 165)
    else
        fn_0x0000(actorSlot, 31, 39)
    end
    return 0
end

function LeaveZone(zoneId, actorSlot)
    return 0
end

function Receive(stream)
    local local0, local1, local2, local3 = 0, 0, 0, 0
    local0 = engine.strm_read(stream, 1)
    if local0 == 1 then
        local3 = engine.strm_read(stream, 1)
        local1 = engine.strm_read(stream, 4)
        local2 = engine.strm_read(stream, 4)
        engine.teleport_player_to(local3, local1, local2, 1)
    end
    return 0
end

function Start()
    return 0
end

function fn_0x0000(arg0, arg1, arg2)
    if engine.teleport_player_to(arg0, arg1, arg2, 0) == 0 then
        return 0
    end
    if engine.is_net() ~= 0 then
        engine.strm_set_size(engine.get_global(3), 0)
        engine.strm_write(engine.get_global(3), 1, 1)
        engine.strm_write(engine.get_global(3), arg0, 1)
        engine.strm_write(engine.get_global(3), arg1, 4)
        engine.strm_write(engine.get_global(3), arg2, 4)
        engine.strm_send(engine.get_global(3))
    end
    return 1
end
