local engine = require("@engine")

local fn_0x0000

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "CA434A51-9B74-417C-88B1-2FC1A1643011")
    engine.set_global(0, "Autobusy")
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
    engine.insert_view(engine.create_obstacle(0, 0, 800, 14))
    engine.insert_view(engine.create_obstacle(569, 391, 785, 410))
    engine.insert_view(engine.create_obstacle(372, 391, 462, 410))
    engine.insert_view(engine.create_obstacle(353, 301, 372, 409))
    engine.insert_view(engine.create_obstacle(785, 337, 800, 499))
    engine.insert_view(engine.create_obstacle(785, 14, 800, 212))
    engine.insert_view(engine.create_obstacle(12, 499, 800, 515))
    engine.insert_view(engine.create_obstacle(0, 14, 12, 515))
    engine.insert_view(engine.create_obstacle(262, 279, 304, 298))
    engine.insert_view(engine.create_obstacle(231, 293, 259, 303))
    engine.insert_view(engine.create_obstacle(40, 336, 71, 343))
    engine.insert_view(engine.create_obstacle(195, 303, 269, 311))
    engine.insert_view(engine.create_obstacle(160, 311, 241, 319))
    engine.insert_view(engine.create_obstacle(126, 319, 201, 330))
    engine.insert_view(engine.create_obstacle(93, 329, 163, 341))
    engine.insert_view(engine.create_obstacle(19, 341, 141, 356))
    engine.insert_view(engine.create_obstacle(50, 356, 88, 364))
    engine.insert_view(engine.create_obstacle(483, 118, 547, 128))
    engine.insert_view(engine.create_obstacle(491, 126, 575, 131))
    engine.insert_view(engine.create_obstacle(516, 133, 597, 136))
    engine.insert_view(engine.create_obstacle(538, 137, 623, 143))
    engine.insert_view(engine.create_obstacle(560, 144, 644, 150))
    engine.insert_view(engine.create_obstacle(584, 151, 677, 159))
    engine.insert_view(engine.create_obstacle(656, 168, 703, 176))
    engine.insert_view(engine.create_obstacle(620, 160, 733, 168))
    engine.insert_view(engine.create_obstacle(266, 123, 410, 127))
    engine.insert_view(engine.create_obstacle(96, 142, 173, 145))
    engine.insert_view(engine.create_obstacle(95, 135, 246, 142))
    engine.insert_view(engine.create_obstacle(93, 127, 411, 135))
    engine.set_insert_mode(2)
    engine.insert_view(engine.create_image(13, 206, 100006))
    engine.insert_view(engine.create_image(478, 46, 100005))
    engine.insert_view(engine.create_image(92, 39, 100004))
    engine.set_insert_mode(1)
    engine.set_insert_mode(0)
    if engine.is_server() ~= 0 then
        engine.define_trace_area(0, 701, 420, 781, 490, 14)
        engine.define_trace_area(1, 17, 23, 97, 93, 14)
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
        fn_0x0000(actorSlot, 715, 436)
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
