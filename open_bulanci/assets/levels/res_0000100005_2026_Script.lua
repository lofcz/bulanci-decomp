local engine = require("@engine")

local function signed(value)
    return (value + 2147483648) % 4294967296 - 2147483648
end

local fn_0x0000, fn_0x042c, fn_0x05bc, fn_0x074c, fn_0x08dc, fn_0x0a6c, fn_0x0bfc, fn_0x0d8c
local fn_0x0f1c, fn_0x10ac

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "C4F1A65C-5057-4D19-B707-F3FF4A008B74")
    engine.set_global(0, "Bludiště")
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
    engine.insert_view(engine.create_obstacle(623, 207, 657, 235))
    engine.insert_view(engine.create_obstacle(52, 242, 91, 460))
    engine.insert_view(engine.create_obstacle(56, 214, 88, 246))
    engine.insert_view(engine.create_obstacle(52, 0, 89, 212))
    engine.insert_view(engine.create_obstacle(353, 76, 385, 101))
    engine.insert_view(engine.create_obstacle(148, 297, 185, 515))
    engine.insert_view(engine.create_obstacle(244, 419, 554, 458))
    engine.insert_view(engine.create_obstacle(237, 265, 277, 350))
    engine.insert_view(engine.create_obstacle(331, 270, 368, 378))
    engine.insert_view(engine.create_obstacle(482, 267, 522, 378))
    engine.insert_view(engine.create_obstacle(611, 233, 651, 515))
    engine.insert_view(engine.create_obstacle(709, 265, 747, 515))
    engine.insert_view(engine.create_obstacle(613, 162, 800, 204))
    engine.insert_view(engine.create_obstacle(461, 60, 800, 102))
    engine.insert_view(engine.create_obstacle(349, 0, 396, 70))
    engine.insert_view(engine.create_obstacle(238, 0, 284, 69))
    engine.insert_view(engine.create_obstacle(243, 165, 555, 203))
    engine.insert_view(engine.create_obstacle(143, 0, 182, 212))
    engine.set_insert_mode(2)
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(620, 206, 100004), 0))
    engine.set_insert_mode(0)
    if engine.is_server() ~= 0 then
        engine.define_trace_area(0, 177, 450, 257, 520, 14)
        engine.define_trace_area(1, 77, -5, 157, 65, 14)
        engine.define_trace_area(2, 387, 289, 467, 359, 14)
        engine.define_trace_area(3, 641, 450, 721, 520, 14)
        engine.define_trace_area(4, 725, 450, 805, 520, 14)
        engine.define_trace_area(5, 725, 96, 805, 166, 14)
        engine.define_trace_area(6, 725, -5, 805, 65, 14)
        engine.define_trace_area(7, 174, -5, 254, 65, 14)
        engine.define_trace_area(8, 279, -5, 359, 65, 14)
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
        fn_0x05bc(actorSlot)
    elseif zoneId == 2 then
        fn_0x074c(actorSlot)
    elseif zoneId == 3 then
        fn_0x08dc(actorSlot)
    elseif zoneId == 4 then
        fn_0x0a6c(actorSlot)
    elseif zoneId == 5 then
        fn_0x0bfc(actorSlot)
    elseif zoneId == 6 then
        fn_0x0d8c(actorSlot)
    elseif zoneId == 7 then
        fn_0x0f1c(actorSlot)
    elseif zoneId == 8 then
        fn_0x10ac(actorSlot)
    else
        fn_0x042c(actorSlot)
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

function fn_0x042c(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 401, 305) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 655, 466) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 112) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 188, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 293, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 91, 11) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end

function fn_0x05bc(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 401, 305) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 655, 466) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 112) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 188, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 293, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 191, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end

function fn_0x074c(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 91, 11) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 655, 466) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 112) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 188, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 293, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 191, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end

function fn_0x08dc(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 91, 11) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 401, 305) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 112) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 188, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 293, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 191, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end

function fn_0x0a6c(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 91, 11) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 401, 305) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 655, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 112) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 188, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 293, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 191, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end

function fn_0x0bfc(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 91, 11) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 401, 305) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 655, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 188, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 293, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 191, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end

function fn_0x0d8c(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 91, 11) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 401, 305) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 655, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 112) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 188, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 293, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 191, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end

function fn_0x0f1c(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 91, 11) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 401, 305) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 655, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 112) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 293, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 191, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end

function fn_0x10ac(arg0)
    local local0, local1 = 0, 0
    local0 = engine.rand(0, 7)
    local1 = local0
    while true do
        if local1 == 1 then
            if fn_0x0000(arg0, 91, 11) == 1 then
                return 1
            end
        elseif local1 == 2 then
            if fn_0x0000(arg0, 401, 305) == 1 then
                return 1
            end
        elseif local1 == 3 then
            if fn_0x0000(arg0, 655, 466) == 1 then
                return 1
            end
        elseif local1 == 4 then
            if fn_0x0000(arg0, 739, 466) == 1 then
                return 1
            end
        elseif local1 == 5 then
            if fn_0x0000(arg0, 739, 112) == 1 then
                return 1
            end
        elseif local1 == 6 then
            if fn_0x0000(arg0, 739, 11) == 1 then
                return 1
            end
        elseif local1 == 7 then
            if fn_0x0000(arg0, 188, 11) == 1 then
                return 1
            end
        else
            if fn_0x0000(arg0, 191, 466) == 1 then
                return 1
            end
        end
        local1 = signed(local1 + 1)
        if local1 == 8 then
            local1 = 0
        end
        if local1 ~= local0 then
            continue
        end
        return 0
    end
end
