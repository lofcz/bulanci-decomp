local engine = require("@engine")

local function signed(value)
    return (value + 2147483648) % 4294967296 - 2147483648
end

local fn_0x0000, fn_0x04a3

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "C05A377E-4B25-4392-8703-80D4D36C1094")
    engine.set_global(0, "Válka")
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
    engine.insert_view(engine.create_image(18, 446, 100009))
    engine.insert_view(engine.create_image(0, 10, 100009))
    engine.insert_view(engine.create_image(734, 466, 100009))
    engine.insert_view(engine.create_obstacle(0, 252, 14, 265))
    engine.insert_view(engine.create_obstacle(359, 8, 373, 26))
    engine.insert_view(engine.create_obstacle(353, 10, 383, 34))
    engine.insert_view(engine.create_obstacle(269, 105, 294, 117))
    engine.insert_view(engine.create_obstacle(266, 79, 278, 86))
    engine.insert_view(engine.create_obstacle(187, 118, 203, 138))
    engine.insert_view(engine.create_obstacle(163, 136, 176, 147))
    engine.insert_view(engine.create_obstacle(87, 182, 107, 200))
    engine.insert_view(engine.create_obstacle(7, 248, 44, 276))
    engine.insert_view(engine.create_obstacle(17, 230, 77, 258))
    engine.insert_view(engine.create_obstacle(43, 212, 97, 240))
    engine.insert_view(engine.create_obstacle(64, 190, 118, 223))
    engine.insert_view(engine.create_obstacle(102, 160, 151, 207))
    engine.insert_view(engine.create_obstacle(143, 142, 186, 184))
    engine.insert_view(engine.create_obstacle(172, 128, 217, 165))
    engine.insert_view(engine.create_obstacle(196, 108, 243, 152))
    engine.insert_view(engine.create_obstacle(236, 83, 279, 127))
    engine.insert_view(engine.create_obstacle(272, 67, 323, 103))
    engine.insert_view(engine.create_obstacle(302, 37, 356, 85))
    engine.insert_view(engine.create_obstacle(344, 25, 379, 63))
    engine.insert_view(engine.create_obstacle(12, 367, 90, 406))
    engine.insert_view(engine.create_obstacle(110, 366, 168, 418))
    engine.insert_view(engine.create_obstacle(181, 369, 426, 412))
    engine.set_insert_mode(2)
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 303, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(671, 0, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(169, 360, 100010), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(99, 355, 100008), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 354, 100006), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 0, 100007), 0))
    engine.set_insert_mode(0)
    if engine.is_server() ~= 0 then
        engine.define_trace_area(0, 9, 437, 89, 507, 14)
        engine.define_trace_area(1, -5, -5, 75, 65, 14)
        engine.define_trace_area(2, 725, 450, 805, 520, 14)
    end
    engine.insert_bulanci()
    engine.insert_vampires()
    engine.insert_opponent(7, 1, 50, 5)
    engine.insert_opponent(7, 1, 50, 5)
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
        fn_0x0000(actorSlot, 739, 466)
    elseif zoneId == 2 then
        fn_0x0000(actorSlot, 9, 11)
    else
        fn_0x04a3(actorSlot)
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

function fn_0x04a3(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 1)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 9, 11) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 2 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end
