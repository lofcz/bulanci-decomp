local engine = require("@engine")

local fn_0x0000

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "8680C86D-EA25-41AA-8562-04156BF8E4B6")
    engine.set_global(0, "Smrtící zájezd")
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
    engine.insert_view(engine.create_image(343, 98, 100005))
    engine.insert_view(engine.create_image(414, 106, 100005))
    engine.insert_view(engine.create_image(486, 108, 100005))
    engine.insert_view(engine.create_image(281, 27, 100005))
    engine.insert_view(engine.create_image(274, 74, 100005))
    engine.insert_view(engine.create_obstacle(405, 416, 455, 431))
    engine.insert_view(engine.create_obstacle(412, 274, 423, 289))
    engine.insert_view(engine.create_obstacle(382, 279, 395, 289))
    engine.insert_view(engine.create_obstacle(444, 221, 458, 230))
    engine.insert_view(engine.create_obstacle(461, 238, 472, 275))
    engine.insert_view(engine.create_obstacle(434, 230, 461, 277))
    engine.insert_view(engine.create_obstacle(423, 239, 433, 277))
    engine.insert_view(engine.create_obstacle(424, 277, 460, 306))
    engine.insert_view(engine.create_obstacle(389, 289, 424, 322))
    engine.insert_view(engine.create_obstacle(682, 239, 700, 291))
    engine.insert_view(engine.create_obstacle(90, 138, 99, 147))
    engine.insert_view(engine.create_obstacle(82, 76, 93, 90))
    engine.insert_view(engine.create_image(555, 178, 100005))
    engine.insert_view(engine.create_image(220, 237, 100005))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(0, 176, 19, 194), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(30, 151, 109, 166), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(113, 137, 152, 160), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(145, 110, 181, 135), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(231, 0, 259, 13), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(185, 0, 231, 42), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(0, 165, 114, 176), 1))
    engine.insert_view(engine.create_obstacle(88, 91, 115, 137))
    engine.insert_view(engine.create_obstacle(65, 89, 88, 141))
    engine.insert_view(engine.create_obstacle(653, 377, 678, 383))
    engine.insert_view(engine.create_obstacle(466, 420, 484, 437))
    engine.insert_view(engine.create_obstacle(493, 405, 508, 421))
    engine.insert_view(engine.create_obstacle(523, 376, 531, 387))
    engine.insert_view(engine.create_obstacle(486, 403, 492, 440))
    engine.insert_view(engine.create_obstacle(650, 358, 663, 368))
    engine.insert_view(engine.create_obstacle(558, 343, 648, 352))
    engine.insert_view(engine.create_obstacle(533, 350, 649, 369))
    engine.insert_view(engine.create_obstacle(531, 379, 551, 401))
    engine.insert_view(engine.create_obstacle(488, 381, 529, 412))
    engine.insert_view(engine.create_obstacle(466, 415, 514, 425))
    engine.insert_view(engine.create_obstacle(453, 428, 490, 450))
    engine.insert_view(engine.create_obstacle(628, 379, 649, 385))
    engine.insert_view(engine.create_obstacle(509, 368, 685, 379))
    engine.insert_view(engine.create_obstacle(649, 381, 692, 407))
    engine.insert_view(engine.create_obstacle(732, 33, 745, 73))
    engine.insert_view(engine.create_obstacle(696, 25, 732, 87))
    engine.insert_view(engine.create_obstacle(653, 31, 693, 53))
    engine.insert_view(engine.create_obstacle(52, 376, 63, 416))
    engine.insert_view(engine.create_obstacle(21, 360, 42, 367))
    engine.insert_view(engine.create_obstacle(15, 418, 45, 426))
    engine.insert_view(engine.create_obstacle(0, 367, 52, 418))
    engine.insert_view(engine.create_obstacle(63, 359, 104, 396))
    engine.insert_view(engine.create_obstacle(479, 174, 492, 179))
    engine.insert_view(engine.create_obstacle(390, 148, 405, 155))
    engine.insert_view(engine.create_obstacle(356, 138, 366, 143))
    engine.insert_view(engine.create_obstacle(310, 124, 320, 130))
    engine.insert_view(engine.create_obstacle(423, 142, 436, 147))
    engine.insert_view(engine.create_obstacle(456, 153, 473, 161))
    engine.insert_view(engine.create_obstacle(492, 158, 541, 163))
    engine.insert_view(engine.create_obstacle(546, 152, 552, 159))
    engine.insert_view(engine.create_obstacle(529, 157, 542, 167))
    engine.insert_view(engine.create_obstacle(508, 161, 526, 173))
    engine.insert_view(engine.create_obstacle(493, 163, 506, 181))
    engine.insert_view(engine.create_obstacle(436, 159, 492, 174))
    engine.insert_view(engine.create_obstacle(406, 147, 456, 159))
    engine.insert_view(engine.create_obstacle(379, 129, 398, 138))
    engine.insert_view(engine.create_obstacle(340, 117, 353, 126))
    engine.insert_view(engine.create_obstacle(366, 138, 422, 147))
    engine.insert_view(engine.create_obstacle(320, 125, 379, 138))
    engine.insert_view(engine.create_obstacle(290, 110, 339, 124))
    engine.set_insert_mode(2)
    engine.insert_view(engine.create_image(287, 38, 100004))
    engine.insert_view(engine.create_image(675, 113, 100006))
    engine.set_insert_mode(1)
    engine.set_insert_mode(0)
    if engine.is_server() ~= 0 then
        engine.define_trace_area(0, 725, 297, 805, 367, 14)
        engine.define_trace_area(1, -5, 224, 75, 294, 14)
    end
    engine.insert_bulanci()
    engine.insert_vampires()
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
        fn_0x0000(actorSlot, 739, 313)
    else
        fn_0x0000(actorSlot, 9, 240)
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
