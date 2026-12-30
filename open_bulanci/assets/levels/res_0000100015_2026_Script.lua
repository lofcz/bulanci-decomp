local engine = require("@engine")

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "280A5615-36D3-49B5-B0AE-D7F566F2D00F")
    engine.set_global(0, "svět 3005")
    return 0
end

function Initialize()
    engine.load_preface(100001)
    engine.set_music(100003, 0)
    engine.set_insert_mode(0)
    engine.insert_view(engine.create_image(0, 0, 100002))
    engine.insert_view(engine.create_obstacle(625, 376, 628, 398))
    engine.insert_view(engine.create_obstacle(613, 380, 623, 410))
    engine.insert_view(engine.create_obstacle(546, 380, 611, 411))
    engine.insert_view(engine.create_obstacle(613, 503, 622, 515))
    engine.insert_view(engine.create_obstacle(535, 398, 613, 514))
    engine.insert_view(engine.create_obstacle(353, 379, 425, 414))
    engine.insert_view(engine.create_obstacle(353, 419, 415, 464))
    engine.insert_view(engine.create_obstacle(332, 457, 407, 499))
    engine.insert_view(engine.create_obstacle(243, 480, 322, 505))
    engine.insert_view(engine.create_obstacle(283, 392, 292, 408))
    engine.insert_view(engine.create_obstacle(148, 374, 171, 406))
    engine.insert_view(engine.create_obstacle(163, 376, 239, 426))
    engine.insert_view(engine.create_obstacle(0, 485, 36, 515))
    engine.insert_view(engine.create_obstacle(64, 467, 95, 490))
    engine.insert_view(engine.create_obstacle(95, 480, 124, 502))
    engine.insert_view(engine.create_obstacle(0, 371, 13, 394))
    engine.insert_view(engine.create_obstacle(650, 153, 666, 161))
    engine.insert_view(engine.create_obstacle(583, 153, 607, 166))
    engine.insert_view(engine.create_obstacle(605, 150, 652, 170))
    engine.insert_view(engine.create_obstacle(576, 100, 673, 151))
    engine.insert_view(engine.create_obstacle(486, 112, 567, 165))
    engine.insert_view(engine.create_obstacle(565, 94, 576, 174))
    engine.insert_view(engine.create_obstacle(477, 90, 491, 171))
    engine.insert_view(engine.create_obstacle(399, 158, 455, 170))
    engine.insert_view(engine.create_obstacle(380, 113, 468, 157))
    engine.insert_view(engine.create_obstacle(189, 109, 205, 159))
    engine.insert_view(engine.create_obstacle(199, 109, 273, 168))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(145, 26, 153, 52), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(138, 13, 154, 30), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(205, 9, 215, 24), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(130, 0, 152, 13), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(196, 23, 222, 82), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(152, 0, 204, 86), 1))
    engine.insert_view(engine.create_obstacle(65, 185, 76, 205))
    engine.insert_view(engine.create_obstacle(67, 167, 84, 183))
    engine.insert_view(engine.create_obstacle(62, 140, 92, 166))
    engine.insert_view(engine.create_obstacle(1, 135, 67, 226))
    engine.insert_view(engine.create_obstacle(551, 284, 568, 301))
    engine.set_insert_mode(2)
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(506, 224, 100014), 182))
    engine.insert_view(engine.set_order_axis(engine.create_image(52, 457, 100013), -40))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 315, 100012), -25))
    engine.insert_view(engine.set_order_axis(engine.create_image(219, 305, 100011), -32))
    engine.insert_view(engine.set_order_axis(engine.create_image(328, 335, 100010), -122))
    engine.insert_view(engine.set_order_axis(engine.create_image(528, 335, 100009), -123))
    engine.insert_view(engine.set_order_axis(engine.create_image(474, 89, 100008), -50))
    engine.insert_view(engine.set_order_axis(engine.create_image(369, 78, 100007), -59))
    engine.insert_view(engine.set_order_axis(engine.create_image(146, 331, 100006), -49))
    engine.insert_view(engine.set_order_axis(engine.create_image(183, 75, 100005), -46))
    engine.insert_view(engine.set_order_axis(engine.create_image(572, 74, 100004), -63))
    engine.set_insert_mode(0)
    engine.insert_bulanci()
    engine.insert_vampires()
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
