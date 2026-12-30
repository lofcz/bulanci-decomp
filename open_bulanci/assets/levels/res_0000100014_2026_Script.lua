local engine = require("@engine")

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "8DCFCC56-35BC-4141-82F9-B46CB402D7C8")
    engine.set_global(0, "Srdeční záležitost")
    return 0
end

function Initialize()
    engine.load_preface(100001)
    engine.set_music(100003, 0)
    engine.set_insert_mode(0)
    engine.insert_view(engine.create_image(0, 0, 100002))
    engine.insert_view(engine.create_obstacle(749, 443, 799, 468))
    engine.insert_view(engine.create_obstacle(0, 205, 64, 220))
    engine.insert_view(engine.create_obstacle(64, 22, 103, 56))
    engine.insert_view(engine.create_obstacle(100, 472, 188, 515))
    engine.insert_view(engine.create_obstacle(375, 469, 469, 515))
    engine.insert_view(engine.create_obstacle(549, 467, 635, 515))
    engine.insert_view(engine.create_obstacle(708, 39, 722, 68))
    engine.insert_view(engine.create_obstacle(720, 0, 800, 70))
    engine.insert_view(engine.create_obstacle(437, 34, 526, 68))
    engine.insert_view(engine.create_obstacle(451, 0, 518, 33))
    engine.insert_view(engine.create_obstacle(620, 0, 646, 186))
    engine.insert_view(engine.create_obstacle(630, 204, 727, 227))
    engine.insert_view(engine.create_obstacle(548, 181, 646, 205))
    engine.insert_view(engine.create_obstacle(707, 318, 800, 384))
    engine.insert_view(engine.create_obstacle(542, 320, 635, 342))
    engine.insert_view(engine.create_obstacle(451, 277, 544, 343))
    engine.insert_view(engine.create_obstacle(352, 293, 460, 315))
    engine.insert_view(engine.create_obstacle(351, 291, 377, 515))
    engine.insert_view(engine.create_obstacle(181, 291, 280, 315))
    engine.insert_view(engine.create_obstacle(370, 182, 473, 205))
    engine.insert_view(engine.create_obstacle(180, 142, 279, 163))
    engine.insert_view(engine.create_obstacle(254, 62, 278, 164))
    engine.insert_view(engine.create_obstacle(280, 139, 373, 205))
    engine.insert_view(engine.create_obstacle(0, 289, 181, 354))
    engine.insert_view(engine.create_obstacle(0, 139, 180, 205))
    engine.set_insert_mode(2)
    engine.insert_view(engine.create_image(723, 0, 100013))
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(746, 425, 100011), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(545, 446, 100010), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(436, 0, 100010), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(66, 24, 100012), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(97, 446, 100010), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(708, 0, 100010), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(377, 446, 100010), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(645, 183, 100009), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(182, 317, 100009), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 205, 100008), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(629, 203, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(707, 318, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(451, 277, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(537, 320, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(183, 139, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(621, 83, 100007), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(254, 60, 100007), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(352, 415, 100007), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(621, 0, 100007), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(352, 315, 100007), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(547, 181, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(375, 182, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 84, 100006), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(280, 139, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(351, 291, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(181, 292, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(88, 290, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(88, 139, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 289, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 139, 100004), 0))
    engine.set_insert_mode(0)
    engine.insert_bulanci()
    return 0
end

function Shutdown()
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
    return 0
end

function LeaveZone(zoneId, actorSlot)
    return 0
end

function Receive(stream)
    return 0
end

function Start()
    return 0
end
