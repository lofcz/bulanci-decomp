local engine = require("@engine")

local function signed(value)
    return (value + 2147483648) % 4294967296 - 2147483648
end

local fn_0x0000, fn_0x049c

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "3838938E-851E-4B0F-AF0B-1CB280234F6B")
    engine.set_global(0, "Tutorial 1")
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
    engine.insert_view(engine.create_obstacle(737, 366, 787, 383))
    engine.insert_view(engine.create_obstacle(425, 398, 474, 415))
    engine.insert_view(engine.create_obstacle(327, 420, 371, 435))
    engine.insert_view(engine.create_obstacle(321, 137, 367, 150))
    engine.insert_view(engine.create_obstacle(247, 133, 294, 148))
    engine.insert_view(engine.create_obstacle(15, 136, 61, 152))
    engine.insert_view(engine.create_obstacle(127, 307, 175, 333))
    engine.insert_view(engine.create_obstacle(655, 302, 730, 359))
    engine.insert_view(engine.create_obstacle(114, 276, 187, 324))
    engine.insert_view(engine.create_obstacle(0, 92, 77, 143))
    engine.insert_view(engine.create_obstacle(724, 325, 800, 373))
    engine.insert_view(engine.create_obstacle(312, 383, 385, 428))
    engine.insert_view(engine.create_obstacle(413, 363, 489, 407))
    engine.insert_view(engine.create_obstacle(235, 90, 383, 140))
    engine.insert_view(engine.create_obstacle(402, 70, 518, 162))
    engine.insert_view(engine.create_obstacle(516, 310, 632, 399))
    engine.insert_view(engine.create_obstacle(197, 424, 310, 515))
    engine.insert_view(engine.create_image(360, 230, 100006))
    engine.insert_view(engine.create_image(313, 449, 100006))
    engine.set_insert_mode(2)
    engine.insert_view(engine.create_image(671, 0, 100008))
    engine.insert_view(engine.create_image(0, 303, 100007))
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(112, 248, 100005), -57))
    engine.insert_view(engine.set_order_axis(engine.create_image(723, 299, 100005), -62))
    engine.insert_view(engine.set_order_axis(engine.create_image(652, 273, 100005), -59))
    engine.insert_view(engine.set_order_axis(engine.create_image(412, 331, 100005), -55))
    engine.insert_view(engine.set_order_axis(engine.create_image(311, 350, 100005), -54))
    engine.insert_view(engine.set_order_axis(engine.create_image(307, 65, 100005), -61))
    engine.insert_view(engine.set_order_axis(engine.create_image(232, 63, 100005), -59))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 67, 100005), -63))
    engine.insert_view(engine.set_order_axis(engine.create_image(194, 395, 100004), -86))
    engine.insert_view(engine.set_order_axis(engine.create_image(514, 282, 100004), -87))
    engine.insert_view(engine.set_order_axis(engine.create_image(400, 44, 100004), -90))
    engine.set_insert_mode(0)
    if engine.is_server() ~= 0 then
        engine.define_trace_area(0, 312, 444, 392, 514, 14)
        engine.define_trace_area(1, 359, 225, 439, 295, 14)
    end
    engine.insert_bulanci()
    engine.insert_opponent(7, 3, 120, 5)
    engine.insert_opponent(7, 2, 120, 4)
    engine.insert_opponent(7, 2, 120, 1)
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
        fn_0x049c(actorSlot)
    else
        fn_0x0000(actorSlot, 373, 241)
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

function fn_0x049c(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 3)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 9, 11) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 9, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 4 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end
