local engine = require("@engine")

local function signed(value)
    return (value + 2147483648) % 4294967296 - 2147483648
end

local fn_0x0000, fn_0x05b0, fn_0x064a, fn_0x06e4

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "311CAC12-DA5E-4275-A8C5-B9EE0815F835")
    engine.set_global(0, "Western")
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
    engine.insert_view(engine.create_obstacle(721, 0, 732, 20))
    engine.insert_view(engine.create_obstacle(434, 171, 455, 183))
    engine.insert_view(engine.create_obstacle(460, 170, 478, 193))
    engine.insert_view(engine.create_obstacle(481, 190, 500, 202))
    engine.insert_view(engine.create_obstacle(500, 189, 568, 214))
    engine.insert_view(engine.create_obstacle(480, 163, 617, 189))
    engine.insert_view(engine.create_obstacle(481, 139, 637, 163))
    engine.insert_view(engine.create_obstacle(481, 116, 658, 139))
    engine.insert_view(engine.create_obstacle(481, 91, 674, 116))
    engine.insert_view(engine.create_obstacle(370, 0, 721, 47))
    engine.insert_view(engine.create_obstacle(424, 91, 481, 170))
    engine.insert_view(engine.create_obstacle(315, 149, 356, 159))
    engine.insert_view(engine.create_obstacle(289, 0, 304, 47))
    engine.insert_view(engine.create_obstacle(261, 87, 274, 111))
    engine.insert_view(engine.create_obstacle(253, 112, 275, 134))
    engine.insert_view(engine.create_obstacle(303, 0, 370, 148))
    engine.insert_view(engine.create_obstacle(275, 47, 303, 148))
    engine.insert_view(engine.create_obstacle(482, 463, 503, 473))
    engine.insert_view(engine.create_obstacle(459, 453, 510, 463))
    engine.insert_view(engine.create_obstacle(442, 432, 523, 452))
    engine.insert_view(engine.create_obstacle(456, 412, 541, 431))
    engine.insert_view(engine.create_obstacle(473, 393, 555, 412))
    engine.insert_view(engine.create_obstacle(488, 374, 571, 393))
    engine.insert_view(engine.create_obstacle(502, 354, 587, 373))
    engine.insert_view(engine.create_obstacle(503, 341, 600, 354))
    engine.insert_view(engine.create_obstacle(542, 303, 574, 314))
    engine.insert_view(engine.create_obstacle(527, 292, 541, 316))
    engine.insert_view(engine.create_obstacle(516, 314, 589, 325))
    engine.insert_view(engine.create_obstacle(506, 325, 607, 341))
    engine.insert_view(engine.create_obstacle(269, 263, 321, 273))
    engine.insert_view(engine.create_obstacle(257, 269, 335, 280))
    engine.insert_view(engine.create_obstacle(247, 279, 343, 289))
    engine.insert_view(engine.create_obstacle(262, 322, 321, 329))
    engine.insert_view(engine.create_obstacle(250, 307, 337, 322))
    engine.insert_view(engine.create_obstacle(244, 288, 344, 307))
    engine.insert_view(engine.create_obstacle(152, 191, 188, 218))
    engine.insert_view(engine.create_obstacle(57, 310, 95, 336))
    engine.set_insert_mode(2)
    engine.insert_view(engine.create_image(437, 0, 100012))
    engine.insert_view(engine.create_image(537, 203, 100009))
    engine.insert_view(engine.create_image(0, 348, 100004))
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(308, 0, 100011), -18))
    engine.insert_view(engine.set_order_axis(engine.create_image(240, 0, 100010), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(433, 241, 100008), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(244, 249, 100007), -37))
    engine.insert_view(engine.set_order_axis(engine.create_image(31, 17, 100006), -8))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 105, 100005), -9))
    engine.set_insert_mode(0)
    if engine.is_server() ~= 0 then
        engine.define_trace_area(0, 8, 9, 88, 79, 14)
        engine.define_trace_area(1, 680, 407, 760, 477, 14)
        engine.define_trace_area(2, 390, 242, 470, 312, 14)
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
        fn_0x064a(actorSlot)
    elseif zoneId == 2 then
        fn_0x06e4(actorSlot)
    else
        fn_0x05b0(actorSlot)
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

function fn_0x05b0(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 1)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 404, 258) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 694, 423) == 1 then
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

function fn_0x064a(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 1)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 404, 258) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 22, 25) == 1 then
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

function fn_0x06e4(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 1)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 694, 423) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 22, 25) == 1 then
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
