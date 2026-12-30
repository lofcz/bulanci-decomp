local engine = require("@engine")

local fn_0x0000

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "1799E4FE-B5C4-4881-8A1C-4B70E022DCE7")
    engine.set_global(0, "Nebezpečná zóna")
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
    engine.insert_view(engine.create_image(0, 0, 100010))
    engine.insert_view(engine.create_image(707, 409, 100010))
    engine.insert_view(engine.create_obstacle(618, 85, 682, 112))
    engine.insert_view(engine.create_obstacle(544, 215, 611, 242))
    engine.insert_view(engine.create_obstacle(658, 350, 724, 378))
    engine.insert_view(engine.create_obstacle(460, 423, 504, 461))
    engine.insert_view(engine.create_obstacle(197, 474, 231, 504))
    engine.insert_view(engine.create_obstacle(323, 344, 363, 374))
    engine.insert_view(engine.create_obstacle(261, 332, 295, 357))
    engine.insert_view(engine.create_obstacle(295, 315, 330, 347))
    engine.insert_view(engine.create_obstacle(44, 291, 80, 318))
    engine.insert_view(engine.create_obstacle(76, 275, 112, 302))
    engine.insert_view(engine.create_obstacle(114, 150, 147, 167))
    engine.insert_view(engine.create_obstacle(112, 115, 180, 152))
    engine.set_insert_mode(2)
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(312, 299, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(25, 238, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(179, 425, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(617, 65, 100007), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(544, 196, 100008), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(657, 330, 100009), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(241, 278, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(100, 92, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(463, 274, 100006), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(109, 65, 100005), 0))
    engine.set_insert_mode(0)
    if engine.is_server() ~= 0 then
        engine.define_trace_area(0, 723, 446, 803, 516, 14)
        engine.define_trace_area(1, 11, 35, 91, 105, 14)
    end
    engine.insert_bulanci()
    engine.insert_opponent(7, 1, 100, 5)
    engine.insert_opponent(7, 1, 100, 1)
    engine.insert_opponent(7, 1, 100, 4)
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
        fn_0x0000(actorSlot, 737, 462)
    else
        fn_0x0000(actorSlot, 25, 51)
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
